//! OpenAI model pricing.
//!
//! ## Pricing source
//!
//! <https://openai.com/api/pricing/>
//!
//! Last synced: 2026-07-24
//!
//! ## OpenAI cache model
//!
//! OpenAI bills a single `cached_tokens` input tier at **50% of the standard
//! input rate** (prompt caching, automatically applied for prompts >1024
//! tokens). There is **no separate cache-creation tier** (unlike Anthropic),
//! so every record below sets [`ModelPricing::cache_creation_per_m_usd`] to
//! `0.0`. The `cache_read` field carries the cached-input rate and
//! `cache_miss` carries the standard (uncached) input rate.
//!
//! ## When OpenAI changes the price sheet
//!
//! 1. Update the constants below.
//! 2. Update `crates/core/tests/pricing_openai_test.rs::matches_published_sheet`.
//! 3. Bump "Last synced" date in this header.
//! 4. Snapshot tests will break before shipping if step 2 is forgotten.
//!
//! All figures are USD per 1M tokens.

use super::ModelPricing;

/// GPT-4o - flagship multimodal model. 128K context.
pub const GPT_4O: ModelPricing = ModelPricing {
    // Standard input $2.50/1M, cached input $1.25/1M (50%).
    cache_read_per_m_usd: 1.25,
    cache_miss_per_m_usd: 2.5,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 10.0,
    context_window: 128_000,
    label: "GPT-4o",
    description: "Flagship multimodal model. Best for most tasks.",
};

/// GPT-4o-mini - cheap, fast, high-volume model. 128K context.
pub const GPT_4O_MINI: ModelPricing = ModelPricing {
    // Standard input $0.15/1M, cached input $0.075/1M (50%).
    cache_read_per_m_usd: 0.075,
    cache_miss_per_m_usd: 0.15,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 0.6,
    context_window: 128_000,
    label: "GPT-4o mini",
    description: "Affordable, fast, high-volume. Best for simple tasks.",
};

/// GPT-4 Turbo - previous-gen flagship. 128K context.
pub const GPT_4_TURBO: ModelPricing = ModelPricing {
    // Standard input $10/1M, cached input $5/1M (50%).
    cache_read_per_m_usd: 5.0,
    cache_miss_per_m_usd: 10.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 30.0,
    context_window: 128_000,
    label: "GPT-4 Turbo",
    description: "Previous-gen flagship with vision. 128K context.",
};

/// GPT-4 (8K context, legacy). No prompt caching tier - cached rate equals
/// standard input. Kept for legacy configs.
pub const GPT_4: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 30.0,
    cache_miss_per_m_usd: 30.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 60.0,
    context_window: 8_192,
    label: "GPT-4",
    description: "Legacy 8K-context GPT-4. No prompt caching.",
};

/// GPT-3.5 Turbo - cheap legacy model. 16K context. No prompt caching.
pub const GPT_3_5_TURBO: ModelPricing = ModelPricing {
    cache_read_per_m_usd: 0.5,
    cache_miss_per_m_usd: 0.5,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 1.5,
    context_window: 16_385,
    label: "GPT-3.5 Turbo",
    description: "Cheap legacy model. 16K context. No prompt caching.",
};

/// o1 - reasoning model. 200K context.
pub const O1: ModelPricing = ModelPricing {
    // Standard input $15/1M, cached input $7.50/1M (50%).
    cache_read_per_m_usd: 7.5,
    cache_miss_per_m_usd: 15.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 60.0,
    context_window: 200_000,
    label: "o1",
    description: "Frontier reasoning model. 200K context.",
};

/// o1-mini - cheaper reasoning model. 128K context.
pub const O1_MINI: ModelPricing = ModelPricing {
    // Standard input $3/1M, cached input $1.50/1M (50%).
    cache_read_per_m_usd: 1.5,
    cache_miss_per_m_usd: 3.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 12.0,
    context_window: 128_000,
    label: "o1-mini",
    description: "Faster, cheaper reasoning. 128K context.",
};

/// o3 - next-gen reasoning model. 200K context.
pub const O3: ModelPricing = ModelPricing {
    // Standard input $15/1M, cached input $7.50/1M (50%).
    cache_read_per_m_usd: 7.5,
    cache_miss_per_m_usd: 15.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 60.0,
    context_window: 200_000,
    label: "o3",
    description: "Next-gen reasoning model. 200K context.",
};

/// o3-mini - cheaper next-gen reasoning model. 200K context.
pub const O3_MINI: ModelPricing = ModelPricing {
    // Standard input $3/1M (high tier), cached input $1.50/1M (50%).
    cache_read_per_m_usd: 1.5,
    cache_miss_per_m_usd: 3.0,
    cache_creation_per_m_usd: 0.0,
    output_per_m_usd: 12.0,
    context_window: 200_000,
    label: "o3-mini",
    description: "Affordable next-gen reasoning. 200K context.",
};

/// Resolve an OpenAI model id to its pricing record. Returns `None` for
/// unknown models - callers must treat that as "cost unknown" (typically
/// 0.0), not "free".
pub fn pricing_for(model: &str) -> Option<&'static ModelPricing> {
    match model {
        "gpt-4o" => Some(&GPT_4O),
        "gpt-4o-mini" => Some(&GPT_4O_MINI),
        "gpt-4-turbo" | "gpt-4-turbo-preview" => Some(&GPT_4_TURBO),
        "gpt-4" | "gpt-4-0613" => Some(&GPT_4),
        "gpt-3.5-turbo" | "gpt-3.5-turbo-0125" => Some(&GPT_3_5_TURBO),
        "o1" => Some(&O1),
        "o1-mini" => Some(&O1_MINI),
        "o3" => Some(&O3),
        "o3-mini" => Some(&O3_MINI),
        _ => None,
    }
}

/// All known model ids paired with their pricing record. Order = UI
/// display order; mirrors the [`deepseek::all_models`] convention so a
/// single edit here covers both pricing and (when wired) the UI catalog.
pub fn all_models() -> &'static [(&'static str, &'static ModelPricing)] {
    &[
        ("gpt-4o", &GPT_4O),
        ("gpt-4o-mini", &GPT_4O_MINI),
        ("gpt-4-turbo", &GPT_4_TURBO),
        ("gpt-4", &GPT_4),
        ("gpt-3.5-turbo", &GPT_3_5_TURBO),
        ("o1", &O1),
        ("o1-mini", &O1_MINI),
        ("o3", &O3),
        ("o3-mini", &O3_MINI),
    ]
}
