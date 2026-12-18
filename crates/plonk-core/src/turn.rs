use super::{
    action::Action,
    config::{MAX_LINES, MAX_ROUNDS, SETTLE_MS},
    error::{Fault, Result},
    guard::{Caution, Verdict, judge},
    instant::instant,
    memory::Memory,
    ports::{Brain, Event, Eyes, Hands, Host, Log, Mode},
    prompt::{Ask, Shot, System},
};

#[derive(Debug)]
pub struct Blind;
#[derive(Debug)]
pub struct Seen<'s>(Shot<'s>);
#[derive(Debug)]
pub struct Planned;

#[derive(Debug)]
#[must_use = "a turn does nothing until it is advanced"]
pub struct Turn<'g, S> {
    goal: &'g str,
    round: u8,
    state: S,
}

#[derive(Debug)]
pub enum Next<'g> {
    Again(Turn<'g, Blind>),
    Done,
}

enum Step {
    Go,
    Halt,
    End,
}

#[derive(Debug)]
pub struct Rig<'r, E, B, H, U> {
    pub eyes: &'r mut E,
    pub brain: &'r mut B,
    pub hands: &'r mut H,
    pub host: &'r mut U,
    pub memory: &'r mut Memory,
    pub os: &'r str,
    pub mode: Mode,
    pub caution: Caution,
}

impl<'g> Turn<'g, Blind> {
    pub const fn new(goal: &'g str) -> Self {
        Self {
            goal,
            round: 0,
            state: Blind,
        }
    }

    #[must_use]
    pub const fn round(&self) -> u8 {
        self.round
    }

    pub fn look(self, eyes: &mut impl Eyes) -> Result<Turn<'g, Seen<'_>>> {
        Ok(Turn {
            goal: self.goal,
            round: self.round,
            state: Seen(eyes.look()?),
        })
    }
}

impl<'g> Turn<'g, Seen<'_>> {
    pub fn plan(
        self,
        brain: &mut impl Brain,
        host: &mut impl Host,
        system: System<'_>,
        (log, memory): (&Log, &Memory),
        reply: &mut String,
    ) -> Result<Turn<'g, Planned>> {
        reply.clear();
        brain.plan(
            &Ask {
                system,
                goal: self.goal,
                log: log.as_str(),
                memory: memory.as_str(),
                shot: self.state.0,
            },
            reply,
            &mut |so_far| host.tell(Event::Draft(so_far)),
        )?;
        Ok(Turn {
            goal: self.goal,
            round: self.round,
            state: Planned,
        })
    }
}

impl<'g> Turn<'g, Planned> {
    pub fn act<H: Hands, U: Host>(
        self,
        reply: &str,
        hands: &mut H,
        host: &mut U,
        (mode, caution): (Mode, Caution),
        notes: (&mut Log, &mut Memory),
    ) -> Result<Next<'g>> {
        let (log, memory) = notes;
        let last = reply
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("```"))
            .take(MAX_LINES)
            .map(|line| {
                run_line(
                    line,
                    hands,
                    host,
                    (mode, caution),
                    (&mut *log, &mut *memory),
                )
            })
            .find(|step| !matches!(step, Ok(Step::Go)))
            .unwrap_or(Ok(Step::Go))?;
        match (last, mode) {
            (Step::End, _) | (_, Mode::DryRun) => Ok(Next::Done),
            (_, Mode::Act) if self.round + 1 >= MAX_ROUNDS => Err(Fault::TooLong(MAX_ROUNDS)),
            (_, Mode::Act) => hands.act(&Action::Wait(SETTLE_MS)).map(|()| {
                Next::Again(Turn {
                    goal: self.goal,
                    round: self.round + 1,
                    state: Blind,
                })
            }),
        }
    }
}

fn run_line<H: Hands, U: Host>(
    line: &str,
    hands: &mut H,
    host: &mut U,
    rules: (Mode, Caution),
    notes: (&mut Log, &mut Memory),
) -> Result<Step> {
    match Action::try_from(line) {
        Err(why) => {
            notes.0.note(format_args!("refused `{line}`: {why}"));
            host.tell(Event::Refused(line, "not a command"));
            Ok(Step::Halt)
        }
        Ok(Action::Say(text)) => {
            host.tell(Event::Said(text));
            Ok(Step::Go)
        }
        Ok(Action::Ask(text)) => {
            host.tell(Event::Asked(text));
            Ok(Step::End)
        }
        Ok(Action::Done(text)) => {
            host.tell(Event::Done(text));
            Ok(Step::End)
        }
        Ok(action) => perform(&action, hands, host, rules, notes),
    }
}

fn perform<H: Hands, U: Host>(
    action: &Action<'_>,
    hands: &mut H,
    host: &mut U,
    (mode, caution): (Mode, Caution),
    (log, memory): (&mut Log, &mut Memory),
) -> Result<Step> {
    if host.stopped() {
        return Err(Fault::Stopped);
    }
    let refusal = match judge(action, caution) {
        Verdict::Deny(why) => Some(why),
        Verdict::Confirm(why) if mode == Mode::Act && !host.allows(action, why) => {
            Some("the user said no")
        }
        Verdict::Confirm(_) | Verdict::Allow => None,
    };
    match (refusal, mode) {
        (Some(why), _) => {
            log.note(format_args!("refused `{action}`: {why}"));
            host.tell(Event::Refused(action.verb().name(), why));
            Ok(Step::Halt)
        }
        (None, Mode::DryRun) => {
            host.tell(Event::Would(*action));
            Ok(Step::Go)
        }
        (None, Mode::Act) => {
            host.tell(Event::Acting(*action));
            match action {
                Action::Remember(fact) => memory.remember(fact),
                Action::Forget(about) => memory.forget(about),
                action => hands.act(action)?,
            }
            log.note(format_args!("ok: {action}"));
            Ok(Step::Go)
        }
    }
}

pub fn run<E: Eyes, B: Brain, H: Hands, U: Host>(
    goal: &str,
    rig: &mut Rig<'_, E, B, H, U>,
    reply: &mut String,
) -> Result<()> {
    let (rules, mut log) = ((rig.mode, rig.caution), Log::default());
    if let Some(action) = instant(goal) {
        return perform(
            &action,
            rig.hands,
            rig.host,
            rules,
            (&mut log, &mut *rig.memory),
        )
        .map(|_| rig.host.tell(Event::Done(action.receipt())));
    }
    let mut turn = Turn::new(goal);
    loop {
        rig.host.tell(Event::Looking(turn.round()));
        let seen = turn.look(rig.eyes)?;
        rig.host.tell(Event::Thinking);
        let planned = seen.plan(
            rig.brain,
            rig.host,
            System { os: rig.os },
            (&log, &*rig.memory),
            reply,
        )?;
        match planned.act(
            reply,
            rig.hands,
            rig.host,
            rules,
            (&mut log, &mut *rig.memory),
        )? {
            Next::Again(next) => turn = next,
            Next::Done => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Action, Brain, Caution, Event, Eyes, Fault, Hands, Host, Memory, Mode, Result, Rig, Shot,
        run,
    };
    use crate::{Ask, config::MAX_ROUNDS};

    #[derive(Default)]
    struct Desk {
        replies: &'static [&'static str],
        asked: usize,
        acted: usize,
        confirmed: usize,
        done: bool,
        agree: bool,
    }

    impl Eyes for Desk {
        fn look(&mut self) -> Result<Shot<'_>> {
            Ok(Shot {
                jpeg: &[],
                width: 1,
                height: 1,
                outline: "",
            })
        }
    }

    impl Brain for Desk {
        fn plan(
            &mut self,
            _: &Ask<'_>,
            reply: &mut String,
            heard: &mut dyn FnMut(&str),
        ) -> Result<()> {
            reply.push_str(self.replies.get(self.asked).copied().unwrap_or("click 1 1"));
            heard(reply);
            self.asked += 1;
            Ok(())
        }
    }

    impl Hands for Desk {
        fn act(&mut self, action: &Action<'_>) -> Result<()> {
            self.acted += usize::from(!matches!(action, Action::Wait(_)));
            Ok(())
        }
    }

    impl Host for Desk {
        fn tell(&mut self, event: Event<'_>) {
            self.done |= matches!(event, Event::Done(_));
        }
        fn allows(&mut self, _: &Action<'_>, _: &str) -> bool {
            self.confirmed += 1;
            self.agree
        }
        fn stopped(&self) -> bool {
            false
        }
    }

    fn drive(
        goal: &str,
        mode: Mode,
        replies: &'static [&'static str],
    ) -> (Result<()>, Desk, Desk, Desk) {
        let (mut eyes, mut brain, mut hands, mut host) = (
            Desk::default(),
            Desk {
                replies,
                ..Desk::default()
            },
            Desk::default(),
            Desk::default(),
        );
        let result = run(
            goal,
            &mut Rig {
                eyes: &mut eyes,
                brain: &mut brain,
                hands: &mut hands,
                host: &mut host,
                memory: &mut Memory::new(String::new(), 100),
                os: "test",
                mode,
                caution: Caution::Risky,
            },
            &mut String::new(),
        );
        (result, brain, hands, host)
    }

    #[test]
    fn a_goal_runs_until_the_model_says_done() {
        let (result, brain, hands, host) = drive(
            "save it",
            Mode::Act,
            &["click 5 5\ntype hi", "key primary+s\ndone saved"],
        );

        assert!(result.is_ok());
        assert_eq!((brain.asked, hands.acted, host.done), (2, 3, true));
    }

    #[test]
    fn a_bad_line_drops_the_lines_after_it() {
        let (_, brain, hands, _) = drive(
            "x",
            Mode::Act,
            &["click 5 5\nclick here\nclick 6 6", "done"],
        );

        assert_eq!((brain.asked, hands.acted), (2, 1));
    }

    #[test]
    fn a_refused_confirmation_does_not_reach_the_hands() {
        let (_, _, hands, host) = drive("x", Mode::Act, &["key shift+delete", "done"]);

        assert_eq!((hands.acted, host.confirmed), (0, 1));
    }

    #[test]
    fn a_denied_line_never_asks_the_user() {
        let (_, _, hands, host) = drive("x", Mode::Act, &["type sudo rm -rf /", "done"]);

        assert_eq!((hands.acted, host.confirmed), (0, 0));
    }

    #[test]
    fn a_dry_run_plans_one_round_and_touches_nothing() {
        let (result, brain, hands, host) = drive("x", Mode::DryRun, &["click 5 5\nkey alt+f4"]);

        assert!(result.is_ok());
        assert_eq!((brain.asked, hands.acted, host.confirmed), (1, 0, 0));
    }

    #[test]
    fn a_goal_that_never_ends_stops_at_the_round_limit() {
        let (result, brain, _, _) = drive("x", Mode::Act, &[]);

        assert!(matches!(result, Err(Fault::TooLong(_))));
        assert_eq!(brain.asked, usize::from(MAX_ROUNDS));
    }

    #[test]
    fn a_command_as_the_goal_needs_no_model() {
        let (result, brain, hands, host) = drive("scroll down", Mode::Act, &[]);

        assert!(result.is_ok());
        assert_eq!((brain.asked, hands.acted, host.done), (0, 1, true));
    }
}
