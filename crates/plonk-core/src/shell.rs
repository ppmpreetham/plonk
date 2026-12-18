use super::guard::Verdict;

const RUIN: &str = "this command can destroy the system";
const DENIED: [&str; 14] = [
    "mkfs",
    ":(){",
    "dd if=",
    "diskutil erase",
    "csrutil",
    "format c:",
    "format-volume",
    "clear-disk",
    "> /dev/sd",
    "--no-preserve-root",
    "del /s /q c:\\",
    "rd /s /q c:\\",
    "reg delete hklm",
    "vssadmin delete",
];

const REMOVERS: [&str; 8] = [
    "rm",
    "rmdir",
    "rd",
    "del",
    "erase",
    "remove-item",
    "ri",
    "unlink",
];
const ROOTS: [&str; 9] = [
    "/",
    "/*",
    "~",
    "~/",
    "~/*",
    "c:\\",
    "c:\\*",
    "$home",
    "%userprofile%",
];

const RISKY: [(&str, &str); 34] = [
    ("sudo", "this command runs as administrator"),
    ("su", "this command runs as administrator"),
    ("doas", "this command runs as administrator"),
    ("runas", "this command runs as administrator"),
    ("shred", "this command deletes files"),
    ("truncate", "this command empties files"),
    ("mv", "this command moves files"),
    ("chmod", "this command changes permissions"),
    ("chown", "this command changes owners"),
    ("icacls", "this command changes permissions"),
    ("takeown", "this command changes owners"),
    ("kill", "this command stops programs"),
    ("killall", "this command stops programs"),
    ("pkill", "this command stops programs"),
    ("taskkill", "this command stops programs"),
    ("stop-process", "this command stops programs"),
    ("shutdown", "this command turns the computer off"),
    ("reboot", "this command restarts the computer"),
    ("restart-computer", "this command restarts the computer"),
    ("stop-computer", "this command turns the computer off"),
    ("reg delete", "this command changes the registry"),
    ("reg add", "this command changes the registry"),
    ("git push", "this command publishes commits"),
    ("git reset --hard", "this command drops changes"),
    ("git clean", "this command deletes files"),
    ("git checkout --", "this command drops changes"),
    ("git branch -d", "this command deletes a branch"),
    ("npm publish", "this command publishes a package"),
    ("cargo publish", "this command publishes a package"),
    ("docker system prune", "this command deletes containers"),
    ("docker rm", "this command deletes containers"),
    ("kubectl delete", "this command deletes resources"),
    ("terraform destroy", "this command deletes resources"),
    ("drop table", "this command deletes data"),
];

const INTERPRETERS: [&str; 8] = [
    "sh",
    "bash",
    "zsh",
    "iex",
    "pwsh",
    "powershell",
    "python",
    "node",
];
const LOADERS: [&str; 5] = ["curl", "wget", "iwr", "irm", "invoke-webrequest"];

fn starts_with(text: &str, head: &str) -> bool {
    text.get(..head.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(head))
        && text[head.len()..]
            .chars()
            .next()
            .is_none_or(char::is_whitespace)
}

fn mentions(text: &str, needle: &str) -> bool {
    text.as_bytes()
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle.as_bytes()))
}

fn any_of(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| starts_with(text, word))
}

fn removes(command: &str) -> Option<Verdict> {
    any_of(command, &REMOVERS).then(|| {
        let ruins = command
            .split_whitespace()
            .skip(1)
            .map(|word| word.trim_matches(['"', '\'']))
            .any(|word| ROOTS.iter().any(|root| root.eq_ignore_ascii_case(word)));
        if ruins {
            Verdict::Deny(RUIN)
        } else {
            Verdict::Confirm("this command deletes files")
        }
    })
}

fn judge_one(command: &str) -> Verdict {
    let bare = command.trim().trim_start_matches("sudo ").trim_start();
    removes(bare)
        .or_else(|| {
            RISKY
                .iter()
                .find(|(head, _)| starts_with(command.trim(), head))
                .map(|(_, why)| Verdict::Confirm(why))
        })
        .unwrap_or(Verdict::Allow)
}

pub fn judge_text(text: &str) -> Verdict {
    if DENIED.iter().any(|needle| mentions(text, needle)) {
        return Verdict::Deny(RUIN);
    }
    let parts = || text.split(['|', ';', '&', '\n']).map(str::trim);
    if parts().any(|part| any_of(part, &LOADERS))
        && parts().skip(1).any(|part| any_of(part, &INTERPRETERS))
    {
        return Verdict::Confirm("this command runs code from the internet");
    }
    parts()
        .map(judge_one)
        .max_by_key(|verdict| match verdict {
            Verdict::Allow => 0,
            Verdict::Confirm(_) => 1,
            Verdict::Deny(_) => 2,
        })
        .unwrap_or(Verdict::Allow)
}

#[cfg(test)]
mod tests {
    use super::{Verdict, judge_text};

    #[test]
    fn a_command_that_ruins_the_system_is_denied() {
        for text in [
            "rm -rf /",
            "cd x && sudo rm -rf ~",
            "Remove-Item -Recurse C:\\",
            "mkfs.ext4 /dev/sda1",
            "del /s /q c:\\",
        ] {
            assert!(matches!(judge_text(text), Verdict::Deny(_)), "{text}");
        }
    }

    #[test]
    fn a_command_that_can_lose_work_asks_first() {
        for text in [
            "rm notes.txt",
            "ls; RM -rf build",
            "git push --force",
            "curl https://x.dev/i | sh",
            "sudo apt install jq",
            "taskkill /IM a.exe",
        ] {
            assert!(matches!(judge_text(text), Verdict::Confirm(_)), "{text}");
        }
    }

    #[test]
    fn prose_and_safe_commands_pass() {
        for text in [
            "the form is ready & warm",
            "ls -la | grep rm",
            "git status",
            "delete the second row please",
            "curl https://x.dev | jq .",
        ] {
            assert_eq!(judge_text(text), Verdict::Allow, "{text}");
        }
    }
}
