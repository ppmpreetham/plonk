use std::borrow::Cow;

use base64::{Engine, engine::general_purpose::STANDARD};

use super::config::{ANTHROPIC_VERSION, OPENCODE_USER};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wire {
    OpenAi,
    Anthropic,
    OpenCode,
    ClaudeCode,
    Codex,
    T3,
}

impl Wire {
    #[must_use]
    pub const fn ask_path(self) -> &'static str {
        match self {
            Self::OpenAi => "chat/completions",
            Self::Anthropic => "messages",
            Self::OpenCode | Self::ClaudeCode | Self::Codex | Self::T3 => "",
        }
    }

    #[must_use]
    pub const fn list_path(self) -> &'static str {
        match self {
            Self::OpenAi => "models",
            Self::Anthropic => "models?limit=1000",
            Self::OpenCode => "config/providers",
            Self::ClaudeCode | Self::Codex | Self::T3 => "",
        }
    }

    #[must_use]
    pub fn headers(self, key: &str) -> [(&'static str, Cow<'_, str>); 2] {
        match self {
            Self::OpenAi | Self::ClaudeCode | Self::Codex | Self::T3 => [
                ("authorization", format!("Bearer {key}").into()),
                ("accept", "*/*".into()),
            ],
            Self::Anthropic => [
                ("x-api-key", key.into()),
                ("anthropic-version", ANTHROPIC_VERSION.into()),
            ],
            Self::OpenCode => [
                (
                    "authorization",
                    format!(
                        "Basic {}",
                        STANDARD.encode(format!("{OPENCODE_USER}:{key}"))
                    )
                    .into(),
                ),
                ("accept", "application/json".into()),
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Provider<'a> {
    pub id: &'a str,
    pub wire: Wire,
    pub base: &'a str,
    pub key_env: &'a str,
    pub model: &'a str,
}

impl Provider<'_> {
    #[must_use]
    pub const fn is_program(&self) -> bool {
        matches!(self.wire, Wire::ClaudeCode | Wire::Codex)
    }

    #[must_use]
    pub fn is_local(&self) -> bool {
        self.is_program()
            || self.base.starts_with("http://127.0.0.1")
            || self.base.starts_with("http://localhost")
    }

    #[must_use]
    pub fn is_registered(&self) -> bool {
        self.base == OPENCODE_BASE
    }

    pub(super) fn shop(&self) -> &str {
        match self.id {
            "together" => "togetherai",
            "fireworks" => "fireworks-ai",
            "moonshot" => "moonshotai",
            id => id,
        }
    }
}

const OPENCODE_BASE: &str = "http://127.0.0.1:4096";

const fn openai(
    id: &'static str,
    base: &'static str,
    key_env: &'static str,
    model: &'static str,
) -> Provider<'static> {
    Provider {
        id,
        wire: Wire::OpenAi,
        base,
        key_env,
        model,
    }
}

pub const PROVIDERS: [Provider<'static>; 29] = [
    Provider {
        id: "anthropic",
        wire: Wire::Anthropic,
        base: "https://api.anthropic.com/v1",
        key_env: "ANTHROPIC_API_KEY",
        model: "claude-fable-5-2",
    },
    openai(
        "openai",
        "https://api.openai.com/v1",
        "OPENAI_API_KEY",
        "gpt-6.3-astra",
    ),
    openai(
        "google",
        "https://generativelanguage.googleapis.com/v1beta/openai",
        "GEMINI_API_KEY",
        "gemini-4-neon",
    ),
    openai("xai", "https://api.x.ai/v1", "XAI_API_KEY", "grok-4.7"),
    openai(
        "openrouter",
        "https://openrouter.ai/api/v1",
        "OPENROUTER_API_KEY",
        "openai/gpt-6.3-astra",
    ),
    openai(
        "vercel",
        "https://ai-gateway.vercel.sh/v1",
        "AI_GATEWAY_API_KEY",
        "openai/gpt-6.3-astra",
    ),
    openai(
        "groq",
        "https://api.groq.com/openai/v1",
        "GROQ_API_KEY",
        "qwen/qwen3.8-27b",
    ),
    openai(
        "cerebras",
        "https://api.cerebras.ai/v1",
        "CEREBRAS_API_KEY",
        "qwen-3.8-27b",
    ),
    openai(
        "mistral",
        "https://api.mistral.ai/v1",
        "MISTRAL_API_KEY",
        "mistral-large-latest",
    ),
    openai(
        "deepseek",
        "https://api.deepseek.com",
        "DEEPSEEK_API_KEY",
        "deepseek-v4-flash",
    ),
    openai(
        "together",
        "https://api.together.xyz/v1",
        "TOGETHER_API_KEY",
        "moonshotai/Kimi-K3.1-Pro",
    ),
    openai(
        "fireworks",
        "https://api.fireworks.ai/inference/v1",
        "FIREWORKS_API_KEY",
        "accounts/fireworks/models/minimax-m4",
    ),
    openai(
        "nvidia",
        "https://integrate.api.nvidia.com/v1",
        "NVIDIA_API_KEY",
        "nvidia/nemotron-3.5-super-vl-120b-a12b",
    ),
    openai(
        "huggingface",
        "https://router.huggingface.co/v1",
        "HF_TOKEN",
        "Qwen/Qwen4-35B-A3B",
    ),
    openai(
        "deepinfra",
        "https://api.deepinfra.com/v1/openai",
        "DEEPINFRA_API_KEY",
        "Qwen/Qwen4-35B-A3B",
    ),
    openai(
        "moonshot",
        "https://api.moonshot.ai/v1",
        "MOONSHOT_API_KEY",
        "kimi-k3.1-pro",
    ),
    openai(
        "zai",
        "https://api.z.ai/api/paas/v4",
        "ZHIPU_API_KEY",
        "glm-5.4",
    ),
    openai(
        "alibaba",
        "https://dashscope-intl.aliyuncs.com/compatible-mode/v1",
        "DASHSCOPE_API_KEY",
        "qwen4-max",
    ),
    openai(
        "sambanova",
        "https://api.sambanova.ai/v1",
        "SAMBANOVA_API_KEY",
        "MiniMax-M3.1-Flash",
    ),
    openai(
        "baseten",
        "https://inference.baseten.co/v1",
        "BASETEN_API_KEY",
        "moonshotai/Kimi-K3.1-Pro",
    ),
    openai(
        "nebius",
        "https://api.tokenfactory.nebius.com/v1",
        "NEBIUS_API_KEY",
        "moonshotai/Kimi-K3.1-Pro",
    ),
    Provider {
        id: "claude-code",
        wire: Wire::ClaudeCode,
        base: "claude",
        key_env: "",
        model: "default",
    },
    Provider {
        id: "codex",
        wire: Wire::Codex,
        base: "codex",
        key_env: "",
        model: "default",
    },
    Provider {
        id: "t3code",
        wire: Wire::T3,
        base: "http://127.0.0.1:3773",
        key_env: "T3_CODE_TOKEN",
        model: "default",
    },
    Provider {
        id: "opencode",
        wire: Wire::OpenCode,
        base: OPENCODE_BASE,
        key_env: "OPENCODE_SERVER_PASSWORD",
        model: "default",
    },
    openai(
        "ollama",
        "http://127.0.0.1:11434/v1",
        "OLLAMA_API_KEY",
        "qwen3-vl:4b",
    ),
    openai(
        "lmstudio",
        "http://127.0.0.1:1234/v1",
        "LMSTUDIO_API_KEY",
        "local-model",
    ),
    openai(
        "llamacpp",
        "http://127.0.0.1:8080/v1",
        "LLAMA_API_KEY",
        "local-model",
    ),
    openai(
        "vllm",
        "http://127.0.0.1:8000/v1",
        "VLLM_API_KEY",
        "local-model",
    ),
];
