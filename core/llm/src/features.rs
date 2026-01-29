//! Provider feature detection capabilities

/// Provider features that can be detected
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderFeature {
    /// Tool calling support
    ToolCalling,

    /// Streaming responses support
    Streaming,

    /// Prompt caching support (e.g., Anthropic)
    PromptCaching,

    /// Thinking tokens support (e.g., Claude Sonnet 4)
    ThinkingTokens,

    /// Multi-modal support (e.g., images, audio)
    MultiModal,

    /// Function calling support (OpenAI-style)
    FunctionCalling,

    /// JSON mode support
    JsonMode,

    /// System message support
    SystemMessages,

    /// Parallel tool calling support
    ParallelToolCalls,

    /// Tool result message support
    ToolResults,
}

impl std::fmt::Display for ProviderFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderFeature::ToolCalling => write!(f, "Tool Calling"),
            ProviderFeature::Streaming => write!(f, "Streaming"),
            ProviderFeature::PromptCaching => write!(f, "Prompt Caching"),
            ProviderFeature::ThinkingTokens => write!(f, "Thinking Tokens"),
            ProviderFeature::MultiModal => write!(f, "Multi-modal"),
            ProviderFeature::FunctionCalling => write!(f, "Function Calling"),
            ProviderFeature::JsonMode => write!(f, "JSON Mode"),
            ProviderFeature::SystemMessages => write!(f, "System Messages"),
            ProviderFeature::ParallelToolCalls => write!(f, "Parallel Tool Calls"),
            ProviderFeature::ToolResults => write!(f, "Tool Results"),
        }
    }
}

/// Provider feature flags
#[derive(Debug, Clone, Default)]
pub struct ProviderFeatures {
    /// Supported features
    pub supported: Vec<ProviderFeature>,

    /// Unsupported features (optional)
    pub unsupported: Vec<ProviderFeature>,

    /// Special provider-specific capabilities
    pub special_capabilities: Vec<String>,
}

impl ProviderFeatures {
    /// Create empty feature set
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a supported feature
    pub fn with_supported(mut self, feature: ProviderFeature) -> Self {
        if !self.supported.contains(&feature) {
            self.supported.push(feature);
        }
        self
    }

    /// Add multiple supported features
    pub fn with_supported_features(mut self, features: &[ProviderFeature]) -> Self {
        for &feature in features {
            if !self.supported.contains(&feature) {
                self.supported.push(feature);
            }
        }
        self
    }

    /// Add an unsupported feature
    pub fn with_unsupported(mut self, feature: ProviderFeature) -> Self {
        if !self.unsupported.contains(&feature) {
            self.unsupported.push(feature);
        }
        self
    }

    /// Add a special capability
    pub fn with_special_capability(mut self, capability: impl Into<String>) -> Self {
        self.special_capabilities.push(capability.into());
        self
    }

    /// Check if a feature is supported
    pub fn supports(&self, feature: ProviderFeature) -> bool {
        self.supported.contains(&feature) && !self.unsupported.contains(&feature)
    }

    /// Get all supported features
    pub fn supported_features(&self) -> &[ProviderFeature] {
        &self.supported
    }

    /// Check if tool calling is supported
    pub fn supports_tool_calling(&self) -> bool {
        self.supports(ProviderFeature::ToolCalling)
    }

    /// Check if streaming is supported
    pub fn supports_streaming(&self) -> bool {
        self.supports(ProviderFeature::Streaming)
    }

    /// Check if prompt caching is supported
    pub fn supports_prompt_caching(&self) -> bool {
        self.supports(ProviderFeature::PromptCaching)
    }

    /// Check if thinking tokens are supported
    pub fn supports_thinking_tokens(&self) -> bool {
        self.supports(ProviderFeature::ThinkingTokens)
    }
}

/// Feature detection trait for providers
pub trait FeatureDetection {
    /// Detect features for this provider
    ///
    /// # Returns
    /// Provider features with supported/unsupported capabilities
    fn detect_features(&self) -> ProviderFeatures;
}

/// Anthropic provider features
pub fn anthropic_features() -> ProviderFeatures {
    ProviderFeatures::new()
        .with_supported_features(&[
            ProviderFeature::ToolCalling,
            ProviderFeature::Streaming,
            ProviderFeature::PromptCaching,
            ProviderFeature::ThinkingTokens,
            ProviderFeature::FunctionCalling,
            ProviderFeature::SystemMessages,
            ProviderFeature::ToolResults,
        ])
        .with_special_capability("Claude 3.5 Sonnet support")
        .with_special_capability("Claude 3.5 Haiku support")
        .with_special_capability("Claude 3 Opus support")
        .with_special_capability("Sonnet 4 thinking tokens")
}

/// OpenAI provider features
pub fn openai_features() -> ProviderFeatures {
    ProviderFeatures::new()
        .with_supported_features(&[
            ProviderFeature::ToolCalling,
            ProviderFeature::Streaming,
            ProviderFeature::FunctionCalling,
            ProviderFeature::JsonMode,
            ProviderFeature::SystemMessages,
            ProviderFeature::ToolResults,
        ])
        .with_special_capability("GPT-4 Turbo support")
        .with_special_capability("GPT-4 support")
        .with_special_capability("GPT-3.5 Turbo support")
        .with_special_capability("OpenAI Responses API")
}

/// Google provider features
pub fn google_features() -> ProviderFeatures {
    ProviderFeatures::new()
        .with_supported_features(&[
            ProviderFeature::ToolCalling,
            ProviderFeature::Streaming,
            ProviderFeature::FunctionCalling,
            ProviderFeature::SystemMessages,
            ProviderFeature::ToolResults,
        ])
        .with_special_capability("Gemini 1.0 Pro support")
        .with_special_capability("Gemini 1.5 Pro support")
        .with_special_capability("Gemini 1.5 Flash support")
        .with_special_capability("Gemini 1.5 Ultra support")
}

/// Z.ai provider features (OpenAI-compatible)
pub fn zai_features() -> ProviderFeatures {
    ProviderFeatures::new()
        .with_supported_features(&[
            ProviderFeature::ToolCalling,
            ProviderFeature::Streaming,
            ProviderFeature::FunctionCalling,
            ProviderFeature::JsonMode,
            ProviderFeature::SystemMessages,
            ProviderFeature::ToolResults,
        ])
        .with_special_capability("GLM-4.7 flagship model support")
        .with_special_capability("GLM-4.6V multimodal model support")
        .with_special_capability("GLM-4.6B model support")
        .with_special_capability("GLM-Image text-to-image support")
        .with_special_capability("CogVideoX-3 video generation support")
        .with_special_capability("OpenAI-compatible API")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_feature_display() {
        assert_eq!(ProviderFeature::ToolCalling.to_string(), "Tool Calling");
        assert_eq!(ProviderFeature::Streaming.to_string(), "Streaming");
        assert_eq!(ProviderFeature::PromptCaching.to_string(), "Prompt Caching");
    }

    #[test]
    fn test_provider_features_empty() {
        let features = ProviderFeatures::new();
        assert!(features.supported.is_empty());
        assert!(features.unsupported.is_empty());
        assert!(features.special_capabilities.is_empty());
    }

    #[test]
    fn test_provider_features_with_supported() {
        let features = ProviderFeatures::new()
            .with_supported(ProviderFeature::ToolCalling)
            .with_supported(ProviderFeature::Streaming);

        assert_eq!(features.supported_features().len(), 2);
        assert!(features.supports_tool_calling());
        assert!(features.supports_streaming());
    }

    #[test]
    fn test_anthropic_features() {
        let features = anthropic_features();
        assert!(features.supports_tool_calling());
        assert!(features.supports_streaming());
        assert!(features.supports_prompt_caching());
        assert!(features.supports_thinking_tokens());
    }

    #[test]
    fn test_openai_features() {
        let features = openai_features();
        assert!(features.supports_tool_calling());
        assert!(features.supports_streaming());
        assert!(!features.supports_prompt_caching());
        assert!(!features.supports_thinking_tokens());
    }

    #[test]
    fn test_google_features() {
        let features = google_features();
        assert!(features.supports_tool_calling());
        assert!(features.supports_streaming());
        assert!(!features.supports_prompt_caching());
        assert!(!features.supports_thinking_tokens());
    }

    #[test]
    fn test_zai_features() {
        let features = zai_features();
        assert!(features.supports_tool_calling());
        assert!(features.supports_streaming());
        assert!(!features.supports_prompt_caching());
        assert!(!features.supports_thinking_tokens());
    }
}
