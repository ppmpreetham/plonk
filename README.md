<div align="center">

<img src="assets/icon.png" width="88" alt="The plonk icon: a blue square with a notch">

# plonk

[![Listed on Rustyard](https://rustyard.store/badge.svg)](https://rustyard.store/apps/plonk/)
  
A tiny notch at the top of your screen that listens, looks, and does the work for you, with any model.

**[plonk.preetham.top](https://plonk.preetham.top)** | [Download](https://github.com/ppmpreetham/plonk/releases/latest)

<img src="website/public/og.png" alt="plonk opengraph">
<img src="assets/readme/demo.gif" width="800" alt="plonk hears 'email Sam that I'm running 10 minutes late', opens a new email, types the address and subject, pastes the message, asks before sending, and sends it">


</div>

## Install

| Windows | macOS | Linux |
| --- | --- | --- |
| [**Download** `.exe`](https://github.com/ppmpreetham/plonk/releases/latest) | [**Download** `.dmg`](https://github.com/ppmpreetham/plonk/releases/latest) | [**Download** `.deb` or `.AppImage`](https://github.com/ppmpreetham/plonk/releases/latest) |

Open it, pick a provider (or sign in with Claude Code, Codex or T3 Code), and download the 14 MB speech model. 

Oh, and finally: hold `ctrl+space` and talk. 

If you prefer building it yourself, see [build from source](#build-from-source).

## Talk, or type

| | |
| --- | --- |
| **Hold** `ctrl+space` | speak, let go, done |
| **Keep listening** | talk freely, end with "stop listening" |
| **Type** | `ctrl+shift+space`, or open the notch |
| **No model needed** | `scroll down`, `new tab`, `copy`, `open notepad` and 20 more run offline at once |

## Any model

<img src="assets/readme/models.png" alt="29 providers: Claude Code, Codex, T3 Code, opencode, Anthropic, OpenAI, Google, xAI, OpenRouter, Vercel, Groq, Cerebras, Mistral, DeepSeek, Together, Fireworks, NVIDIA, Hugging Face, DeepInfra, Moonshot, Z.ai, Alibaba, SambaNova, Baseten, Nebius, Ollama, LM Studio, llama.cpp and vLLM">

Use the Claude Code, Codex or T3 Code login you already have, or run it fully local.

<table>
<tr>
<td width="50%"><img src="assets/readme/settings-model.png" alt="The Model settings: provider, sign in, model and a backup model"></td>
<td width="50%"><img src="assets/readme/settings-voice.png" alt="The Voice settings: a 14 MB on-device speech model, hold to talk or keep listening, a wake word and your own words"></td>
</tr>
<tr>
<td align="center"><sub>Pick a brain, and a backup for when it fails</sub></td>
<td align="center"><sub>Speech becomes text on your computer, from 14 MB</sub></td>
</tr>
</table>

## Every OS

<img src="assets/readme/desktops.png" alt="The same notch on Windows, macOS and Linux">

<sub>From the website demo</sub>

## Make it yours

<img src="assets/readme/settings-looks.png" width="640" alt="Nine skins: Black, Graphite, Midnight, Paper, Glass, Amp, Aqua, Steel and Neon">

Nine skins, six finishes, a colour ring, 21 downloadable theme families, and optional cursor effects.

## It asks before anything you can't undo

<img src="assets/readme/safety.png" alt="plonk refuses to type rm -rf ~ and asks before git push --force">


Guardrails and keeps things secure, ensuring delete, rm, mkfs and other commands are under your supervision.

## Compared

Read from each project's own page in December 2026. A dash means the page doesn't say.

| | plonk | [Skydive](https://openai.com/index/meet-skydive/) | [freefall](https://github.com/walidboulanouar/freefall) | [opensky](https://github.com/saadkamal/opensky) | [HeyClicky](https://www.heyclicky.com/) |
| --- | --- | --- | --- | --- | --- |
| **Runs on** | Windows, macOS, Linux | macOS | macOS; Windows and Linux in preview | macOS, Windows, Linux | macOS, Windows |
| **Price** | Free, MIT | Paid ChatGPT plans | Free, MIT | Free, MIT | Free download |
| **Open source** | ✅ | ❌ | ✅ | ✅ | First version only |
| **Built with** | Rust | – | Python, Swift | Electron | – |
| **Models** | 29 providers, coding agents, any OpenAI-compatible server | OpenAI | OpenAI, Anthropic, Gemini, OpenRouter, local | ChatGPT, Gemini, OpenRouter, local | – |
| **Speech stays local** | Always | ❌ | Optional | By default | – |
| **Live screen video** | ❌ a picture each step | ✅ | ✅ | Optional | – |
| **Reads controls, not only pixels** | ✅ | – | ✅ | ✅ | – |
| **Asks before risky steps** | ✅ some never run | – | ✅ | ✅ | – |
| **Dry run** | ✅ | – | ✅ | – | – |
| **Works in the background** | ❌ | – | ✅ macOS | – | ✅ |
| **Other agents can drive it (MCP)** | ❌ | – | ✅ | Proposed | – |
| **Records the screen to share** | ✅ | – | – | – | – |
| **Themes** | ✅ | – | – | – | – |

## More

<details>
<summary><b>Connect opencode, Claude Code, Codex, T3 Code or your own server</b></summary>

- **opencode:** run `opencode serve --port 4096` and choose `opencode`. Paste its password if it has one, or set
  `OPENCODE_SERVER_PASSWORD`. Each request uses a fresh session with no tools, removed afterwards.
- **Claude Code and Codex:** install and sign in once (`claude`, `codex login`). plonk runs them with every tool off.
- **T3 Code:** choose `t3code`, press **Sign in**, approve plonk in your browser at **Supervised**. Every agent T3 knows
  becomes a model. If one asks to use a tool, plonk stops that run.
- **Anything else:** set `PLONK_BASE_URL` (and `PLONK_API_KEY`) and use `"model": "custom/<model>"`.

</details>

<details>
<summary><b>Set up T3 Code, step by step</b></summary>

1. Open T3 Code and leave it running.
2. If your browser has never opened this T3, pair it first: run `t3 pair` and open the link it prints.
3. In plonk's settings, choose `t3code` and press **Sign in**. Your browser opens T3's approval page.
4. Under **What it may do**, pick **Supervised**, then press **Approve Supervised**. The page starts on
   **Read only**, which lets plonk sign in but not ask anything.
5. Press **Show models** and pick one, such as `claudeAgent/claude-haiku-5-5`.

If plonk says it was *approved for read-only access*, sign in again and pick **Supervised**. Each question runs as a
Supervised thread with no project, which plonk archives when it has the answer.

</details>

<details>
<summary><b>Settings file</b></summary>

`~/.plonk/config.json` holds only what differs from the default.

| setting | values |
| --- | --- |
| `model`, `fallback` | `provider/model`, or `provider` for its default |
| `voice`, `voice_quality` | `nemo` or `whisper`; `fast` or `accurate` |
| `voice_model` | a speech model file of your own |
| `talk` | `hold` (default) or `open`, which keeps listening |
| `talk_key`, `ask_key` | such as `ctrl+space` or `alt+shift+d` |
| `wake_word` | said before a request while plonk keeps listening |
| `words` | names to spell right, or `heard = written`, with commas between |
| `caution` | `risky` (default), `always`, `never` |
| `theme` | `black`, `graphite`, `midnight`, `paper`, `glass`, `amp`, `aqua`, `steel`, `neon`, or `family/Name` |
| `ground`, `accent` | `#rrggbb` |
| `finish` | `flat`, `glass`, `gloss`, `metal`, `lcd`, `neon` |
| `cursor` | `off` (default), `comet`, `ripple`, `glow`, `sparks` |
| `memory` | bytes, 2000 by default, 0 for none |
| `linger` | seconds an answer stays open |
| `paste`, `show_speech`, `update` | on by default |
| `speak`, `dry_run`, `text_blur`, `text_typing`, `reduce_motion` | off by default |

On Linux, window commands use `wmctrl` and `xdotool`, so they need X11.

</details>

<details id="build-from-source">
<summary><b>Build from source</b></summary>

Rust 1.89+, and [pharynx](https://github.com/ppmpreetham/pharynx) beside this repository (`../pharynx`). A C++
compiler builds the video encoder; Whisper also needs CMake and Clang.

```sh
cargo build --release                         # target/release/plonk
cargo build --release --no-default-features   # without Whisper and spoken answers
cargo install cargo-packager --locked
cd crates/plonk && cargo packager --release   # target/packages: .exe, .dmg, .deb, .AppImage
```

Tagging `v0.1.0` runs [release.yml](.github/workflows/release.yml) on all three systems and drafts a release with
`SHA256SUMS`.

</details>

<details>
<summary><b>What leaves your computer</b></summary>

Each step sends one screenshot of the primary display (at most 1280 px), your request, the steps so far, your
memory file, and up to 80 control names and positions, to the provider you chose. With a local model nothing
leaves. Audio never leaves. plonk also asks GitHub for updates twice a day (you can turn it off) and downloads
speech models and themes when you ask. Keys are plain text in `~/.plonk/keys.json`. No telemetry.

</details>
