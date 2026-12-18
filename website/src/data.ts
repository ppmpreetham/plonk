export const repo = "https://github.com/ppmpreetham/plonk";
export const download = `${repo}/releases/latest`;

export const at = (path: string) => `${import.meta.env.BASE_URL.replace(/\/?$/, "/")}${path.replace(/^\//, "")}`;
export const version = "0.1.0";

export const name = "plonk";
export const tagline = "Use your computer, hands free";
export const description =
  "Use your computer, hands free. plonk is a free, open-source notch that listens, sees your screen and does the work, with any AI model.";

export const abilities = [
  "Hold ctrl+space and speak, or keep it listening until you say \"stop listening\"; type with ctrl+shift+space.",
  "Speech becomes text on your own computer with NVIDIA NeMo or Whisper; the smallest model is 14 MB.",
  "Works with 29 model providers, including Claude Code, Codex, T3 Code, opencode, Ollama, LM Studio, llama.cpp and vLLM, with a backup model.",
  "Uses the pointer and keyboard like a person: clicks, drags, scrolls, keys, pastes text and restores your clipboard.",
  "Opens apps by name, moves, minimises and closes windows, and takes screenshots or MP4 recordings straight to the clipboard.",
  "Reads the on-screen controls, not only pixels, and remembers small facts about you in a file you can edit.",
  "Never types commands that wipe a disk; asks before deleting, sending, sudo, git push or closing windows; lets go when you move the mouse.",
  "Nine skins, six finishes, a colour ring and 21 downloadable theme families.",
];

export type Finish = "flat" | "glass" | "gloss" | "metal" | "lcd" | "neon";

export interface Skin {
  name: string;
  notch: string;
  text: string;
  accent: string;
  finish: Finish;
}

export const skins: Skin[] = [
  { name: "Black", notch: "#000000", text: "#f5f5f7", accent: "#0a84ff", finish: "flat" },
  { name: "Graphite", notch: "#1c1c1e", text: "#f5f5f7", accent: "#0a84ff", finish: "flat" },
  { name: "Midnight", notch: "#0b1020", text: "#eef1fa", accent: "#0a84ff", finish: "flat" },
  { name: "Paper", notch: "#f5f5f2", text: "#111111", accent: "#0a84ff", finish: "flat" },
  { name: "Glass", notch: "#202530", text: "#f7f9fc", accent: "#64d2ff", finish: "glass" },
  { name: "Amp", notch: "#181c22", text: "#72f0a8", accent: "#00e676", finish: "lcd" },
  { name: "Aqua", notch: "#185fb4", text: "#f2f8ff", accent: "#64d2ff", finish: "gloss" },
  { name: "Steel", notch: "#c3c7cd", text: "#1a1d21", accent: "#0066cc", finish: "metal" },
  { name: "Neon", notch: "#100718", text: "#f7ecff", accent: "#ff2d95", finish: "neon" },
];

export const cursors = ["Comet", "Ripple", "Glow", "Sparks"];

export interface Model {
  name: string;
  url: string;
  icon: string;
  kind: "plan" | "cloud" | "local";
}

export const models: Model[] = [
  { name: "Claude Code", url: "https://claude.com/product/claude-code", icon: "claudecode-color", kind: "plan" },
  { name: "Codex", url: "https://openai.com/codex/", icon: "codex-color", kind: "plan" },
  { name: "T3 Code", url: "https://t3.codes", icon: "/logos/t3.png", kind: "plan" },
  { name: "opencode", url: "https://opencode.ai", icon: "opencode", kind: "plan" },
  { name: "Anthropic", url: "https://www.anthropic.com", icon: "anthropic", kind: "cloud" },
  { name: "OpenAI", url: "https://openai.com", icon: "openai", kind: "cloud" },
  { name: "Google", url: "https://ai.google.dev", icon: "gemini-color", kind: "cloud" },
  { name: "xAI", url: "https://x.ai", icon: "xai", kind: "cloud" },
  { name: "OpenRouter", url: "https://openrouter.ai", icon: "openrouter", kind: "cloud" },
  { name: "Vercel", url: "https://vercel.com/ai-gateway", icon: "vercel", kind: "cloud" },
  { name: "Groq", url: "https://groq.com", icon: "groq", kind: "cloud" },
  { name: "Cerebras", url: "https://www.cerebras.ai", icon: "cerebras-color", kind: "cloud" },
  { name: "Mistral", url: "https://mistral.ai", icon: "mistral-color", kind: "cloud" },
  { name: "DeepSeek", url: "https://www.deepseek.com", icon: "deepseek-color", kind: "cloud" },
  { name: "Together", url: "https://www.together.ai", icon: "together-color", kind: "cloud" },
  { name: "Fireworks", url: "https://fireworks.ai", icon: "fireworks", kind: "cloud" },
  { name: "NVIDIA", url: "https://build.nvidia.com", icon: "nvidia", kind: "cloud" },
  { name: "Hugging Face", url: "https://huggingface.co", icon: "huggingface-color", kind: "cloud" },
  { name: "DeepInfra", url: "https://deepinfra.com", icon: "deepinfra", kind: "cloud" },
  { name: "Moonshot", url: "https://platform.moonshot.ai", icon: "moonshot", kind: "cloud" },
  { name: "Z.ai", url: "https://z.ai", icon: "zai", kind: "cloud" },
  { name: "Alibaba", url: "https://www.alibabacloud.com/en/product/modelstudio", icon: "alibaba-color", kind: "cloud" },
  { name: "SambaNova", url: "https://sambanova.ai", icon: "sambanova", kind: "cloud" },
  { name: "Baseten", url: "https://www.baseten.co", icon: "baseten", kind: "cloud" },
  { name: "Nebius", url: "https://nebius.com", icon: "nebius", kind: "cloud" },
  { name: "Ollama", url: "https://ollama.com", icon: "ollama", kind: "local" },
  { name: "LM Studio", url: "https://lmstudio.ai", icon: "lmstudio", kind: "local" },
  { name: "llama.cpp", url: "https://github.com/ggml-org/llama.cpp", icon: "/logos/ggml.png", kind: "local" },
  { name: "vLLM", url: "https://vllm.ai", icon: "vllm-color", kind: "local" },
];


export const compare = {
  columns: ["plonk", "OpenAI Skydive", "freefall", "opensky", "HeyClicky"],
  rows: [
    ["Runs on", "Windows, macOS, Linux", "macOS", "macOS; Windows, Linux preview", "macOS, Windows, Linux", "macOS, Windows"],
    ["Price", "Free, MIT", "Some ChatGPT plans", "Free, MIT", "Free, MIT", "Free download"],
    ["Open source", "Yes", "No", "Yes", "Yes", "First version"],
    ["Models", "29 providers and coding agents", "OpenAI", "Several and local", "Several and local", "?"],
    ["Speech stays local", "Always", "No", "Optional", "By default", "?"],
    ["Live screen video", "No, a picture a step", "Yes", "Yes", "Optional", "?"],
    ["Reads controls", "Yes", "?", "Yes", "Yes", "?"],
    ["Dry run", "Yes", "?", "Yes", "?", "?"],
    ["Records the screen", "Yes", "?", "?", "?", "?"],
    ["Themes", "Yes", "?", "?", "?", "?"],
  ],
};

export const faq = [
  {
    q: "Is it free?",
    a: "Yes, and MIT licensed. You pay your model provider, or nothing at all with a local model or a coding-agent plan you already have.",
  },
  {
    q: "Does my voice leave the computer?",
    a: "Never. NeMo or Whisper turn speech into text on your machine. Only the request, one screenshot and the list of controls go to the model you chose.",
  },
  {
    q: "Can I use Claude Code, Codex or T3 Code?",
    a: "Yes. plonk runs them with their tools turned off, so they only read the screenshot and answer. T3 Code signs in once in your browser, at Supervised.",
  },
  {
    q: "What stops it from doing something bad?",
    a: "Commands that wipe a disk are never typed. Deleting, sending, sudo, git push and closing windows ask first. Move the mouse and it lets go.",
  },
];
