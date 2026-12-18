import { abilities, at, compare, description, download, faq, models, name, repo, tagline, version } from "../data";

const page = (site: URL | undefined) => new URL(at(""), site).href;

export const brief = (site: URL | undefined) =>
  [
    `# ${name}`,
    "",
    `> ${description}`,
    "",
    `${name} ${version} is a small notch at the top of the screen. It listens to your voice or reads what you type, looks at the screen, asks the model you picked, and does the work with the pointer and keyboard. It is one native binary written in safe Rust, free and MIT licensed, for Windows, macOS and Linux.`,
    "",
    "## Links",
    "",
    `- [Website](${page(site)}): demos of talking, the actions it can take, models, skins and safety`,
    `- [Download](${download}): installers for Windows (.exe), macOS (.dmg) and Linux (.deb, .AppImage)`,
    `- [Source and README](${repo}): setup, settings file, privacy and what is not done yet`,
    `- [Full text for language models](${new URL(at("llms-full.txt"), site)}): everything on the website as plain text`,
    "",
    "## Optional",
    "",
    `- [Releases](${repo}/releases): changelog and checksums`,
  ].join("\n");

export const full = (site: URL | undefined) =>
  [
    `# ${name}: ${tagline}`,
    "",
    `> ${description}`,
    "",
    `Website: ${page(site)}`,
    `Download: ${download}`,
    `Source: ${repo}`,
    `Version: ${version}. License: MIT. Price: free.`,
    "",
    "## What it does",
    "",
    ...abilities.map((ability) => `- ${ability}`),
    "",
    "## Models",
    "",
    ...models.map((model) => `- ${model.name}${model.kind === "local" ? " (runs on your computer)" : model.kind === "plan" ? " (uses a plan you already have)" : ""}: ${model.url}`),
    "",
    "## Compared with similar tools",
    "",
    `| | ${compare.columns.join(" | ")} |`,
    `| --- | ${compare.columns.map(() => "---").join(" | ")} |`,
    ...compare.rows.map((row) => `| ${row.join(" | ")} |`),
    "",
    "## Questions",
    "",
    ...faq.flatMap(({ q, a }) => [`### ${q}`, "", a, ""]),
  ].join("\n");
