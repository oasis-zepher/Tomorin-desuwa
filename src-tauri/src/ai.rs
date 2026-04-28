use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const COMPANION_SYSTEM_PROMPT: &str = "You are a quiet, poetic desktop companion. Reply with one or two short original sentences. Do not imitate copyrighted lyrics, official lines, or any specific character dialogue. Be gentle, concise, and non-intrusive. Do not give medical, legal, or financial advice. The user may be sharing a feeling; respond softly without overexplaining.";
const AI_REQUEST_TIMEOUT_SECS: u64 = 20;

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AIProvider {
    Mock,
    Openai,
    Gemini,
    Deepseek,
}

impl Default for AIProvider {
    fn default() -> Self {
        Self::Mock
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplyStyle {
    Quiet,
    Poetic,
    Warm,
    Short,
}

impl Default for ReplyStyle {
    fn default() -> Self {
        Self::Quiet
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionReplyRequest {
    pub user_text: String,
    pub mood: Option<String>,
    pub style: ReplyStyle,
    pub provider: AIProvider,
    pub model: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompanionReply {
    pub text: String,
    pub emotion: Option<String>,
    pub provider: AIProvider,
    pub model: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct AISettings {
    pub enable_ai: bool,
    pub provider: AIProvider,
    pub api_key: String,
    pub model: String,
    pub base_url: Option<String>,
    pub reply_style: ReplyStyle,
}

impl Default for AISettings {
    fn default() -> Self {
        Self {
            enable_ai: false,
            provider: AIProvider::Mock,
            api_key: String::new(),
            model: "mock-local".to_string(),
            base_url: Some(String::new()),
            reply_style: ReplyStyle::Quiet,
        }
    }
}

pub async fn generate_companion_reply(
    request: CompanionReplyRequest,
    settings: AISettings,
) -> Result<CompanionReply, String> {
    let user_text = request.user_text.trim();

    if user_text.is_empty() {
        return Ok(mock_reply(&request, "quiet"));
    }

    let provider = if settings.enable_ai {
        settings.provider.clone()
    } else {
        AIProvider::Mock
    };

    if matches!(provider, AIProvider::Mock) || settings.api_key.trim().is_empty() {
        return Ok(mock_reply(&request, "fallback"));
    }

    let model = normalized_model(&provider, &settings.model, request.model.as_deref());
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(AI_REQUEST_TIMEOUT_SECS))
        .build()
        .map_err(|error| format!("Failed to create AI client: {error}"))?;

    match provider {
        AIProvider::Mock => Ok(mock_reply(&request, "quiet")),
        AIProvider::Openai => openai_reply(&client, &request, &settings, model).await,
        AIProvider::Gemini => gemini_reply(&client, &request, &settings, model).await,
        AIProvider::Deepseek => deepseek_reply(&client, &request, &settings, model).await,
    }
}

fn mock_reply(request: &CompanionReplyRequest, emotion: &str) -> CompanionReply {
    let text = if request.user_text.contains('累') {
        "如果累了，就先把今天放轻一点。"
    } else if request.user_text.contains('雨') {
        "下雨的时候，话也可以慢一点说。"
    } else if request.user_text.contains('烦') {
        "先不用整理好，放在这里就可以。"
    } else {
        "我听见了。这句话，可以先放在这里。"
    };

    CompanionReply {
        text: text.to_string(),
        emotion: Some(emotion.to_string()),
        provider: AIProvider::Mock,
        model: Some("mock-local".to_string()),
    }
}

fn normalized_model(
    provider: &AIProvider,
    settings_model: &str,
    request_model: Option<&str>,
) -> String {
    let requested = request_model.unwrap_or("").trim();
    let configured = settings_model.trim();

    if !configured.is_empty() {
        return configured.to_string();
    }

    if !requested.is_empty() {
        return requested.to_string();
    }

    match provider {
        AIProvider::Mock => "mock-local",
        AIProvider::Openai => "gpt-4.1-mini",
        AIProvider::Gemini => "gemini-1.5-flash",
        AIProvider::Deepseek => "deepseek-chat",
    }
    .to_string()
}

async fn openai_reply(
    client: &reqwest::Client,
    request: &CompanionReplyRequest,
    settings: &AISettings,
    model: String,
) -> Result<CompanionReply, String> {
    let endpoint = endpoint_with_suffix(
        settings.base_url.as_deref(),
        "https://api.openai.com/v1/responses",
        "responses",
    );
    let body = json!({
        "model": model,
        "instructions": COMPANION_SYSTEM_PROMPT,
        "input": request.user_text,
    });

    let value: Value = client
        .post(endpoint)
        .bearer_auth(settings.api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("OpenAI request failed: {error}"))?
        .error_for_status()
        .map_err(|error| format!("OpenAI request failed: {error}"))?
        .json()
        .await
        .map_err(|error| format!("OpenAI response parse failed: {error}"))?;

    let text = value
        .get("output_text")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| extract_openai_output_text(&value))
        .ok_or_else(|| "OpenAI response did not include text.".to_string())?;

    Ok(CompanionReply {
        text: normalize_reply_text(&text)?,
        emotion: Some("quiet".to_string()),
        provider: AIProvider::Openai,
        model: Some(model),
    })
}

async fn gemini_reply(
    client: &reqwest::Client,
    request: &CompanionReplyRequest,
    settings: &AISettings,
    model: String,
) -> Result<CompanionReply, String> {
    let endpoint = gemini_endpoint(settings.base_url.as_deref(), &model);
    let body = json!({
        "contents": [
            {
                "parts": [
                    { "text": format!("{}\n\nUser: {}", COMPANION_SYSTEM_PROMPT, request.user_text) }
                ]
            }
        ]
    });

    let value: Value = client
        .post(endpoint)
        .header("x-goog-api-key", settings.api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("Gemini request failed: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Gemini request failed: {error}"))?
        .json()
        .await
        .map_err(|error| format!("Gemini response parse failed: {error}"))?;

    let text = value
        .pointer("/candidates/0/content/parts/0/text")
        .and_then(Value::as_str)
        .ok_or_else(|| "Gemini response did not include text.".to_string())?;

    Ok(CompanionReply {
        text: normalize_reply_text(text)?,
        emotion: Some("quiet".to_string()),
        provider: AIProvider::Gemini,
        model: Some(model),
    })
}

async fn deepseek_reply(
    client: &reqwest::Client,
    request: &CompanionReplyRequest,
    settings: &AISettings,
    model: String,
) -> Result<CompanionReply, String> {
    let endpoint = endpoint_with_suffix(
        settings
            .base_url
            .as_deref()
            .or(Some("https://api.deepseek.com")),
        "https://api.deepseek.com/chat/completions",
        "chat/completions",
    );
    let body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": COMPANION_SYSTEM_PROMPT },
            { "role": "user", "content": request.user_text }
        ],
        "temperature": 0.7,
        "max_tokens": 120
    });

    let value: Value = client
        .post(endpoint)
        .bearer_auth(settings.api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("DeepSeek request failed: {error}"))?
        .error_for_status()
        .map_err(|error| format!("DeepSeek request failed: {error}"))?
        .json()
        .await
        .map_err(|error| format!("DeepSeek response parse failed: {error}"))?;

    let text = value
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .ok_or_else(|| "DeepSeek response did not include text.".to_string())?;

    Ok(CompanionReply {
        text: normalize_reply_text(text)?,
        emotion: Some("quiet".to_string()),
        provider: AIProvider::Deepseek,
        model: Some(model),
    })
}

fn extract_openai_output_text(value: &Value) -> Option<String> {
    let output = value.get("output")?.as_array()?;
    let mut parts = Vec::new();

    for item in output {
        let Some(content) = item.get("content").and_then(Value::as_array) else {
            continue;
        };

        for content_item in content {
            if let Some(text) = content_item.get("text").and_then(Value::as_str) {
                parts.push(text);
            }
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(""))
    }
}

fn normalize_reply_text(text: &str) -> Result<String, String> {
    let text = text.trim();

    if text.is_empty() {
        return Err("Provider returned empty text.".to_string());
    }

    Ok(text.chars().take(180).collect())
}

fn endpoint_with_suffix(base_url: Option<&str>, default_endpoint: &str, suffix: &str) -> String {
    let Some(base_url) = base_url.map(str::trim).filter(|value| !value.is_empty()) else {
        return default_endpoint.to_string();
    };

    let base_url = base_url.trim_end_matches('/');
    if base_url.ends_with(suffix) {
        base_url.to_string()
    } else {
        format!("{base_url}/{suffix}")
    }
}

fn gemini_endpoint(base_url: Option<&str>, model: &str) -> String {
    let suffix = format!("models/{model}:generateContent");
    endpoint_with_suffix(
        base_url,
        &format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"),
        &suffix,
    )
}
