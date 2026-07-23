//! Anthropic model pricing.
//!
//! ## Pricing source
//!
//! <https://www.anthropic.com/pricing#api>
//!
//! Last synced: 2026-07-24
//!
//! ## Anthropic cache model
//!
//! Anthropic bills **two** cache tiers on top of the standard (uncached)
//! input rate, exposed via `cache_read_input_tokens` and
//! `cache_creation_input_tokens` on the API response:
//!
//! - **cache_read** (`cache_read_per_m_usd`): cached prompt segments replayed
//!   on a subsequent request. Billed at **10% of the standard input rate**
//!   (i.e. 90% off). Carried here as the explicit cached-read figure.
//! - **cache_creation** (`cache_creation_per_m_usd`): prompt segments written
//!   to the cache for the first time. Billed at **125% of the standard input
//!   rate** (i.e. 1.25x). This is the Anthropic-only tier - DeepSeek/OpenAI
//!   leave it at `0.0`.
//! - **cache_miss** (`cache_miss_per_m_usd`): the standard uncached input
//!   rate. Per Anthropic's convention the cache tiers derive from this.
//!
//! Per-turn `prompt_tokens` = cache_read + cache_creation + cache_miss.
//!
//! ## When Anthropic changes the price sheet
//!
//! 1. Update the constants below.
//! 2. Update `crates/core/tests/pricing_anthropic_test.rs::matches_published_sheet`.
//! 3. Bump "Last synced" date in this header.
//! 4. Snapshot tests will break before shipping if step 2 is forgotten.
//!
//! All figures are USD per 1M tokens.

use super::ModelPricing;

/// Claude 3.5 Sonnet - balanced flagship. 200K context.
/// Standard input $3/1M; cache_read $0.30 (10%); cache_creation $3.75 (125%).
pub const CLAUDE_3_5_SONNET: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 0.3,
    cache_miss_per_m_usd: 3.0,
    cache_creation_per_m_usd: 3.75,
    output_per_m_usd: 15.0,
    context_window: 200_000,
    label: "Claude 3.5 Sonnet",
    description: "Balanced flagship. Best for most tasks. 200K context.",
};

/// Claude 3.5 Haiku - fast, cheap, high-volume. 200K context.
/// Standard input $0.80/1M; cache_read $0.08 (10%); cache_creation $1.00 (125%).
pub const CLAUDE_3_5_HAIKU: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 0.08,
    cache_miss_per_m_usd: 0.8,
    cache_creation_per_m_usd: 1.0,
    output_per_m_usd: 4.0,
    context_window: 200_000,
    label: "Claude 3.5 Haiku",
    description: "Fast, affordable, high-volume. 200K context.",
};

/// Claude 3 Opus - top-tier reasoning (legacy). 200K context.
/// Standard input $15/1M; cache_read $1.50 (10%); cache_creation $18.75 (125%).
pub const CLAUDE_3_OPUS: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 1.5,
    cache_miss_per_m_usd: 15.0,
    cache_creation_per_m_usd: 18.75,
    output_per_m_usd: 75.0,
    context_window: 200_000,
    label: "Claude 3 Opus",
    description: "Top-tier reasoning (legacy). 200K context.",
};

/// Claude 3 Sonnet - previous-gen balanced. 200K context.
/// Standard input $3/1M; cache_read $0.30 (10%); cache_creation $3.75 (125%).
pub const CLAUDE_3_SONNET: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 0.3,
    cache_miss_per_m_usd: 3.0,
    cache_creation_per_m_usd: 3.75,
    output_per_m_usd: 15.0,
    context_window: 200_000,
    label: "Claude 3 Sonnet",
    description: "Previous-gen balanced model. 200K context.",
};

/// Claude 3 Haiku - previous-gen cheap model. 200K context.
/// Standard input $0.25/1M; cache_read $0.025 (10%); cache_creation $0.3125 (125%).
pub const CLAUDE_3_HAIKU: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 0.025,
    cache_miss_per_m_usd: 0.25,
    cache_creation_per_m_usd: 0.3125,
    output_per_m_usd: 1.25,
    context_window: 200_000,
    label: "Claude 3 Haiku",
    description: "Previous-gen cheap, fast model. 200K context.",
};

/// Resolve an Anthropic model id to its pricing record. Returns `None` for
/// unknown models - callers must treat that as "cost unknown" (typically
/// 0.0), not "free".
pub fn pricing_for(model: &str) -> Option<&'static ModelPricing> {
    match model {
        "claude-3-5-sonnet-latest" | "claude-3-5-sonnet-20241022" => Some(&CLAUDE_3_5_SONNET),
        "claude-3-5-haiku-latest" | "claude-3-5-haiku-20241022" => Some(&CLAUDE_3_5_HAIKU),
        "claude-3-opus-latest" | "claude-3-opus-20240229" => Some(&CLAUDE_3_OPUS),
        "claude-3-sonnet-20240229" => Some(&CLAUDE_3_SONNET),
        "claude-3-haiku-20240307" => Some(&CLAUDE_3_HAIKU),
        _ => None,
    }
}

/// All known model ids paired with their pricing record. Order = UI
/// display order; mirrors the [`deepseek::all_models`] convention so a
/// single edit here covers both pricing and (when wired) the UI catalog.
pub fn all_models() -> &'static [(&'static str, &'static ModelPricing)] {
    &[
        ("claude-3-5-sonnet-latest", &CLAUDE_3_5_SONNET),
        ("claude-3-5-haiku-latest", &CLAUDE_3_5_HAIKU),
        ("claude-3-opus-latest", &CLAUDE_3_OPUS),
        ("claude-3-sonnet-20240229", &CLAUDE_3_SONNET),
        ("claude-3-haiku-20240307", &CLAUDE_3_HAIKU),
    ]
}
