// These are the HTTP methods to add to client.rs

/// Error type for HTTP requests
#[derive(Debug)]
pub enum AnthropicRequestError {
    Authentication,
    RateLimit,
    Timeout,
    Network(String),
    ApiError(String),
}

/// Make a POST request to Anthropic API
pub async fn post_request<T: Serialize, R: for<'de> Deserialize<'de>>(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    path: &str,
    body: &T,
    rate_limiter: &crate::rate_limit::RateLimiter,
) -> Result<R, AnthropicRequestError> {
    // Estimate tokens for rate limiting
    let tokens = crate::client::estimate_messages_token_count(&body.messages);
    if let Err(e) = rate_limiter.acquire(tokens).await {
        return Err(AnthropicRequestError::RateLimit);
    }

    let url = format!("{}{}", base_url, path);

    let response = client
        .post(&url)
        .header("x-api-key", api_key)
        .header("anthropic-version", crate::types::API_VERSION)
        .header("content-type", "application/json")
        .json(body)
        .send()
        .await
        .map_err(|e| AnthropicRequestError::Network(format!("{}", e)))?;

    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        match status.as_u16() {
            401 => return Err(AnthropicRequestError::Authentication),
            429 => return Err(AnthropicRequestError::RateLimit),
            _ => return Err(AnthropicRequestError::ApiError(body)),
        }
    }

    response.json::<R>().await.map_err(|e| AnthropicRequestError::ApiError(format!("{}", e)))
}

/// Parse SSE event from chunk
pub fn parse_sse_event(chunk: &str) -> Result<SSEEvent, String> {
    if chunk.is_empty() {
        return Err("Empty chunk".to_string());
    }

    // Simple SSE parsing - format: "event: {type}\ndata: {json}\n\n"
    let lines: Vec<&str> = chunk.lines().collect();
    
    let mut event_type = String::new();
    let mut data = String::new();
    
    for line in lines {
        if line.starts_with("event:") {
            event_type = line[6..].trim().to_string();
        } else if line.starts_with("data:") {
            data = line[5..].trim().to_string();
        }
    }

    if data.is_empty() {
        return Err("No data in SSE event".to_string());
    }

    // Parse JSON data
    let json_value: serde_json::Value = serde_json::from_str(&data)
        .map_err(|e| format!("Failed to parse SSE JSON: {}", e))?;

    let index = json_value.get("index").and_then(|v| v.as_u64()).map(|v| v as u32);
    
    let delta = json_value.get("delta").and_then(|v| {
        if let serde_json::Value::Object(map) = v {
            Some(map)
        } else {
            None
        }
    });

    let text = delta.and_then(|d| d.get("text").and_then(|t| t.as_str()).map(|s| s.to_string()));
    let error_message = json_value.get("error").and_then(|e| e.as_str()).map(|s| s.to_string());

    let usage = if let Some(usage_val) = json_value.get("usage") {
        if let serde_json::Value::Object(map) = usage_val {
            let input_tokens = map.get("input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or(0);
            let output_tokens = map.get("output_tokens").and_then(|v| v.as_u64()).map(|v| v as u32).unwrap_or(0);
            Some(SSEUsage {
                input_tokens,
                output_tokens,
                cache_read_input_tokens: map.get("cache_read_input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32),
                cache_creation_input_tokens: map.get("cache_creation_input_tokens").and_then(|v| v.as_u64()).map(|v| v as u32),
            })
        } else {
            None
        }
    } else {
        None
    };

    Ok(SSEEvent {
        event_type,
        index,
        delta,
        text,
        error_message,
        usage,
    })
}

/// SSE Event
#[derive(Debug)]
pub struct SSEEvent {
    pub event_type: String,
    pub index: Option<u32>,
    pub delta: Option<serde_json::Map<String, serde_json::Value>>,
    pub text: Option<String>,
    pub error_message: Option<String>,
    pub usage: Option<SSEUsage>,
}

/// SSE Usage
#[derive(Debug)]
pub struct SSEUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub cache_read_input_tokens: Option<u32>,
    pub cache_creation_input_tokens: Option<u32>,
}
