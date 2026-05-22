use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const COMPANION_SYSTEM_PROMPT: &str = "You are a quiet, poetic desktop companion. Reply with one or two short original sentences. Do not imitate copyrighted lyrics, official lines, or any specific character dialogue. Be gentle, concise, and non-intrusive. Do not give medical, legal, or financial advice. The user may be sharing a feeling; respond softly without overexplaining.";
const AI_REQUEST_TIMEOUT_SECS: u64 = 20;
const DEFAULT_MOCK_MODEL: &str = "mock-local";
const DEFAULT_OPENAI_MODEL: &str = "gpt-5.5";
const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
const DEFAULT_DEEPSEEK_MODEL: &str = "deepseek-v4-flash";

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
            model: DEFAULT_MOCK_MODEL.to_string(),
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
        model: Some(DEFAULT_MOCK_MODEL.to_string()),
    }
}

fn normalized_model(
    provider: &AIProvider,
    settings_model: &str,
    request_model: Option<&str>,
) -> String {
    let requested = request_model.unwrap_or("").trim();
    let configured = settings_model.trim();

    if is_model_compatible(provider, configured) {
        return configured.to_string();
    }

    if is_model_compatible(provider, requested) {
        return requested.to_string();
    }

    default_model(provider).to_string()
}

fn default_model(provider: &AIProvider) -> &'static str {
    match provider {
        AIProvider::Mock => DEFAULT_MOCK_MODEL,
        AIProvider::Openai => DEFAULT_OPENAI_MODEL,
        AIProvider::Gemini => DEFAULT_GEMINI_MODEL,
        AIProvider::Deepseek => DEFAULT_DEEPSEEK_MODEL,
    }
}

fn is_model_compatible(provider: &AIProvider, model: &str) -> bool {
    let model = model.trim();

    if model.is_empty() {
        return false;
    }

    if is_stale_builtin_model(model) {
        return false;
    }

    match provider {
        AIProvider::Mock => model == DEFAULT_MOCK_MODEL,
        AIProvider::Openai => {
            model != DEFAULT_MOCK_MODEL
                && !model.starts_with("gemini-")
                && !model.starts_with("deepseek-")
        }
        AIProvider::Gemini => model.starts_with("gemini-"),
        AIProvider::Deepseek => model.starts_with("deepseek-"),
    }
}

fn is_stale_builtin_model(model: &str) -> bool {
    matches!(model, "gpt-4.1-mini" | "gemini-1.5-flash" | "deepseek-chat")
}

fn companion_prompt(style: &ReplyStyle) -> String {
    format!(
        "{}\n{}",
        COMPANION_SYSTEM_PROMPT,
        reply_style_instruction(style)
    )
}

fn reply_style_instruction(style: &ReplyStyle) -> &'static str {
    match style {
        ReplyStyle::Quiet => "Style: quiet, plain, and restrained.",
        ReplyStyle::Poetic => "Style: softly poetic, but still original and concise.",
        ReplyStyle::Warm => "Style: warm and direct without overexplaining.",
        ReplyStyle::Short => "Style: very short. Prefer one sentence.",
    }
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
    let instructions = companion_prompt(&request.style);
    let body = json!({
        "model": model,
        "instructions": instructions,
        "input": request.user_text,
        "max_output_tokens": 120
    });

    let value = send_json_request(
        client
            .post(endpoint)
            .bearer_auth(settings.api_key.trim())
            .json(&body),
        "OpenAI",
    )
    .await?;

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
    let system_prompt = companion_prompt(&request.style);
    let body = json!({
        "systemInstruction": {
            "parts": [
                { "text": system_prompt }
            ]
        },
        "contents": [
            {
                "role": "user",
                "parts": [
                    { "text": request.user_text }
                ]
            }
        ],
        "generationConfig": {
            "temperature": 0.7,
            "maxOutputTokens": 120
        }
    });

    let value = send_json_request(
        client
            .post(endpoint)
            .header("x-goog-api-key", settings.api_key.trim())
            .json(&body),
        "Gemini",
    )
    .await?;

    let text = extract_gemini_output_text(&value)
        .ok_or_else(|| "Gemini response did not include text.".to_string())?;

    Ok(CompanionReply {
        text: normalize_reply_text(&text)?,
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
    let system_prompt = companion_prompt(&request.style);
    let body = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": request.user_text }
        ],
        "temperature": 0.7,
        "max_tokens": 120
    });

    let value = send_json_request(
        client
            .post(endpoint)
            .bearer_auth(settings.api_key.trim())
            .json(&body),
        "DeepSeek",
    )
    .await?;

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

fn extract_gemini_output_text(value: &Value) -> Option<String> {
    let parts = value
        .pointer("/candidates/0/content/parts")?
        .as_array()?
        .iter()
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>();

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(""))
    }
}

async fn send_json_request(
    request: reqwest::RequestBuilder,
    provider: &str,
) -> Result<Value, String> {
    let response = request
        .send()
        .await
        .map_err(|error| format!("{provider} request failed: {error}"))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| format!("{provider} response read failed: {error}"))?;

    if !status.is_success() {
        return Err(format_provider_error(provider, status, &text));
    }

    serde_json::from_str(&text)
        .map_err(|error| format!("{provider} response parse failed: {error}"))
}

fn format_provider_error(provider: &str, status: reqwest::StatusCode, body: &str) -> String {
    let message = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| extract_provider_error_message(&value))
        .unwrap_or_else(|| truncate_for_error(body));

    if message.is_empty() {
        format!("{provider} request failed: HTTP {status}")
    } else {
        format!("{provider} request failed: HTTP {status}: {message}")
    }
}

fn extract_provider_error_message(value: &Value) -> Option<String> {
    value
        .pointer("/error/message")
        .and_then(Value::as_str)
        .or_else(|| value.pointer("/error/status").and_then(Value::as_str))
        .or_else(|| value.get("message").and_then(Value::as_str))
        .or_else(|| value.get("detail").and_then(Value::as_str))
        .map(ToOwned::to_owned)
}

fn truncate_for_error(text: &str) -> String {
    text.trim().chars().take(500).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_model_when_provider_changed_from_mock() {
        assert_eq!(
            normalized_model(&AIProvider::Openai, "mock-local", Some("mock-local")),
            DEFAULT_OPENAI_MODEL
        );
        assert_eq!(
            normalized_model(&AIProvider::Gemini, "mock-local", Some("mock-local")),
            DEFAULT_GEMINI_MODEL
        );
        assert_eq!(
            normalized_model(&AIProvider::Deepseek, "mock-local", Some("mock-local")),
            DEFAULT_DEEPSEEK_MODEL
        );
    }

    #[test]
    fn migrates_stale_builtin_models() {
        assert_eq!(
            normalized_model(&AIProvider::Openai, "gpt-4.1-mini", None),
            DEFAULT_OPENAI_MODEL
        );
        assert_eq!(
            normalized_model(&AIProvider::Gemini, "gemini-1.5-flash", None),
            DEFAULT_GEMINI_MODEL
        );
        assert_eq!(
            normalized_model(&AIProvider::Deepseek, "deepseek-chat", None),
            DEFAULT_DEEPSEEK_MODEL
        );
    }

    #[test]
    fn appends_provider_endpoint_suffixes() {
        assert_eq!(
            endpoint_with_suffix(Some("https://api.openai.com/v1"), "", "responses"),
            "https://api.openai.com/v1/responses"
        );
        assert_eq!(
            endpoint_with_suffix(
                Some("https://api.deepseek.com/chat/completions"),
                "",
                "chat/completions"
            ),
            "https://api.deepseek.com/chat/completions"
        );
        assert_eq!(
            gemini_endpoint(
                Some("https://generativelanguage.googleapis.com/v1beta"),
                DEFAULT_GEMINI_MODEL
            ),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent"
        );
    }

    #[test]
    fn extracts_provider_text_shapes() {
        let openai = json!({
            "output": [
                {
                    "content": [
                        { "type": "output_text", "text": "hello" },
                        { "type": "output_text", "text": " world" }
                    ]
                }
            ]
        });
        let gemini = json!({
            "candidates": [
                {
                    "content": {
                        "parts": [
                            { "text": "hello" },
                            { "text": " world" }
                        ]
                    }
                }
            ]
        });

        assert_eq!(
            extract_openai_output_text(&openai).as_deref(),
            Some("hello world")
        );
        assert_eq!(
            extract_gemini_output_text(&gemini).as_deref(),
            Some("hello world")
        );
    }

    #[test]
    fn formats_provider_error_message() {
        let body = json!({
            "error": {
                "message": "invalid model"
            }
        })
        .to_string();

        assert_eq!(
            format_provider_error("OpenAI", reqwest::StatusCode::BAD_REQUEST, &body),
            "OpenAI request failed: HTTP 400 Bad Request: invalid model"
        );
    }
}
