export interface Mail {
  from: string;
  to: string;
  subject: string;
  text: string;
  at: string;
  unread: boolean;
}

export type Folder = "inbox" | "sent" | "drafts";

export const mailbox: Record<Folder, Mail[]> = {
  inbox: [
    {
      from: "Priya Shah",
      to: "me",
      subject: "Deck for Thursday",
      text: "Hi,\n\nHere is the latest version, with the new pricing slide. Could you look it over before Thursday?\n\nPriya",
      at: "9:12",
      unread: true,
    },
    {
      from: "Sam Okafor",
      to: "me",
      subject: "Lunch?",
      text: "Are we still on for lunch at noon? I booked the place on 5th.\n\nSam",
      at: "8:30",
      unread: true,
    },
    {
      from: "Mum",
      to: "me",
      subject: "Photos from Sunday",
      text: "Sending them in two batches, the first is attached. Call me when you get a minute!\n\nLove, Mum",
      at: "Yesterday",
      unread: true,
    },
    {
      from: "Linear",
      to: "me",
      subject: "3 issues assigned to you",
      text: "PLK-112 Notch flicker on resume\nPLK-118 Cursor trail in light mode\nPLK-121 Faster wake word",
      at: "Yesterday",
      unread: false,
    },
    {
      from: "Hidden Bonus",
      to: "me",
      subject: "Psst, try the notch",
      text: "Click the notch and type one of these:\n\ndo a barrel roll\nparty\ndark mode\nwho are you\nsudo make me a sandwich\n\nOr press ↑ ↑ ↓ ↓ ← → ← → B A anywhere on the page.",
      at: "Mon",
      unread: false,
    },
  ],
  sent: [
    {
      from: "me",
      to: "Priya Shah",
      subject: "Re: Pricing",
      text: "Looks good, one small change on slide four.",
      at: "Mon",
      unread: false,
    },
  ],
  drafts: [],
};

export const plonkReply: Mail = {
  from: "plonk",
  to: "me",
  subject: "You emailed me!",
  text: "Hi,\n\nI live in your notch, so I read this before you even hit send.\n\nGo on, try \"do a barrel roll\".\n\nplonk",
  at: "now",
  unread: true,
};
