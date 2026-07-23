//! Anthropic pricing snapshot - break me when Anthropic changes the
//! price sheet at <https://www.anthropic.com/pricing#api>.

use deepseek_core::pricing::{
    self,
    anthropic::{
        CLAUDE_3_5_HAIKU, CLAUDE_3_5_SONNET, CLAUDE_3_HAIKU, CLAUDE_3_OPUS, CLAUDE_3_SONNET,
    },
    ProviderId, UsageBreakdown,
};

#[test]
fn matches_published_sheet_2026_07_24() {
    // Claude 3.5 Sonnet: input $3/1M, cache_read $0.30 (10%), cache_creation
    // $3.75 (125%), output $15/1M.
    assert_eq!(CLAUDE_3_5_SONNET.cache_read_per_m_usd, 0.3);
    assert_eq!(CLAUDE_3_5_SONNET.cache_miss_per_m_usd, 3.0);
    assert_eq!(CLAUDE_3_5_SONNET.cache_creation_per_m_usd, 3.75);
    assert_eq!(CLAUDE_3_5_SONNET.output_per_m_usd, 15.0);
    assert_eq!(CLAUDE_3_5_SONNET.context_window, 200_000);

    // Claude 3.5 Haiku: input $0.80/1M, cache_read $0.08 (10%),
    // cache_creation $1.00 (125%), output $4/1M.
    assert_eq!(CLAUDE_3_5_HAIKU.cache_read_per_m_usd, 0.08);
    assert_eq!(CLAUDE_3_5_HAIKU.cache_miss_per_m_usd, 0.8);
    assert_eq!(CLAUDE_3_5_HAIKU.cache_creation_per_m_usd, 1.0);
    assert_eq!(CLAUDE_3_5_HAIKU.output_per_m_usd, 4.0);
    assert_eq!(CLAUDE_3_5_HAIKU.context_window, 200_000);

    // Claude 3 Opus: input $15/1M, cache_read $1.50 (10%), cache_creation
    // $18.75 (125%), output $75/1M.
    assert_eq!(CLAUDE_3_OPUS.cache_read_per_m_usd, 1.5);
    assert_eq!(CLAUDE_3_OPUS.cache_miss_per_m_usd, 15.0);
    assert_eq!(CLAUDE_3_OPUS.cache_creation_per_m_usd, 18.75);
    assert_eq!(CLAUDE_3_OPUS.output_per_m_usd, 75.0);
    assert_eq!(CLAUDE_3_OPUS.context_window, 200_000);

    // Claude 3 Sonnet: input $3/1M, cache_read $0.30 (10%), cache_creation
    // $3.75 (125%), output $15/1M.
    assert_eq!(CLAUDE_3_SONNET.cache_read_per_m_usd, 0.3);
    assert_eq!(CLAUDE_3_SONNET.cache_miss_per_m_usd, 3.0);
    assert_eq!(CLAUDE_3_SONNET.cache_creation_per_m_usd, 3.75);
    assert_eq!(CLAUDE_3_SONNET.output_per_m_usd, 15.0);
    assert_eq!(CLAUDE_3_SONNET.context_window, 200_000);

    // Claude 3 Haiku: input $0.25/1M, cache_read $0.025 (10%),
    // cache_creation $0.3125 (125%), output $1.25/1M.
    assert_eq!(CLAUDE_3_HAIKU.cache_read_per_m_usd, 0.025);
    assert_eq!(CLAUDE_3_HAIKU.cache_miss_per_m_usd, 0.25);
    assert_eq!(CLAUDE_3_HAIKU.cache_creation_per_m_usd, 0.3125);
    assert_eq!(CLAUDE_3_HAIKU.output_per_m_usd, 1.25);
    assert_eq!(CLAUDE_3_HAIKU.context_window, 200_000);
}

#[test]
fn cache_read_is_ten_percent_of_input() {
    // Anthropic bills cache_read at 90% off (10% of standard input).
    for (_, p) in pricing::anthropic::all_models() {
        assert!(
            (p.cache_read_per_m_usd - 0.1 * p.cache_miss_per_m_usd).abs() < 1e-9,
            "{}: cache_read {} != 0.1 * input {}",
            p.label,
            p.cache_read_per_m_usd,
            p.cache_miss_per_m_usd
        );
    }
}

#[test]
fn cache_creation_is_125_percent_of_input() {
    // Anthropic bills cache_creation at 125% of standard input.
    for (_, p) in pricing::anthropic::all_models() {
        assert!(
            (p.cache_creation_per_m_usd - 1.25 * p.cache_miss_per_m_usd).abs() < 1e-9,
            "{}: cache_creation {} != 1.25 * input {}",
            p.label,
            p.cache_creation_per_m_usd,
            p.cache_miss_per_m_usd
        );
    }
}

#[test]
fn known_models_resolve_some() {
    for (id, _) in pricing::anthropic::all_models() {
        assert!(
            pricing::anthropic::pricing_for(id).is_some(),
            "{id} should resolve"
        );
    }
    // Spot-check the primary families the task requires.
    assert!(pricing::anthropic::pricing_for("claude-3-5-sonnet-latest").is_some());
    assert!(pricing::anthropic::pricing_for("claude-3-5-haiku-latest").is_some());
    assert!(pricing::anthropic::pricing_for("claude-3-opus-latest").is_some());
    assert!(pricing::anthropic::pricing_for("claude-3-sonnet-20240229").is_some());
    assert!(pricing::anthropic::pricing_for("claude-3-haiku-20240307").is_some());
}

#[test]
fn unknown_model_returns_none() {
    assert!(pricing::anthropic::pricing_for("claude-99-not-real").is_none());
}

#[test]
fn dispatch_via_provider_id_returns_anthropic_table() {
    // The top-level dispatch must route ProviderId::Anthropic to this table.
    let p = pricing::context_window(ProviderId::Anthropic, "claude-3-5-sonnet-latest");
    assert_eq!(p, 200_000);
    // Unknown Anthropic model falls back to the safe default window, not 0.
    assert_eq!(
        pricing::context_window(ProviderId::Anthropic, "ghost"),
        131_072
    );
}

#[test]
fn unknown_model_returns_zero_cost() {
    let u = UsageBreakdown {
        output_tokens: 1000,
        ..Default::default()
    };
    assert_eq!(
        pricing::compute_cost(ProviderId::Anthropic, "ghost-model-9000", u),
        0.0
    );
}

#[test]
fn sonnet_typical_request_arithmetic() {
    // 1M of each tier (cache_read + cache_miss + cache_creation + output).
    // cost = 0.30 + 3.0 + 3.75 + 15.0 = 22.05
    let u = UsageBreakdown {
        cache_read_tokens: 1_000_000,
        cache_miss_tokens: 1_000_000,
        cache_creation_tokens: 1_000_000,
        output_tokens: 1_000_000,
    };
    let c = pricing::compute_cost(ProviderId::Anthropic, "claude-3-5-sonnet-latest", u);
    let expected = CLAUDE_3_5_SONNET.cache_read_per_m_usd
        + CLAUDE_3_5_SONNET.cache_miss_per_m_usd
        + CLAUDE_3_5_SONNET.cache_creation_per_m_usd
        + CLAUDE_3_5_SONNET.output_per_m_usd;
    assert!((c - expected).abs() < 1e-9, "cost = {c}, expected {expected}");
    assert!(c > 0.0, "cost must be non-zero for a known model");
}

#[test]
fn cache_creation_billed_separately() {
    // 1M cache_creation tokens on 3.5 Sonnet alone: 3.75
    let u = UsageBreakdown {
        cache_creation_tokens: 1_000_000,
        ..Default::default()
    };
    let c = pricing::compute_cost(ProviderId::Anthropic, "claude-3-5-sonnet-latest", u);
    assert!((c - 3.75).abs() < 1e-9, "cache_creation cost = {c}");
}

#[test]
fn cache_savings_typical_request() {
    // 1M cache_read on 3.5 Sonnet: savings = (3.0 - 0.30) * 1.0 = $2.70
    let s = pricing::cache_savings_usd(ProviderId::Anthropic, "claude-3-5-sonnet-latest", 1_000_000);
    assert!((s - 2.7).abs() < 1e-9, "savings = {s}");
}

#[test]
fn aliases_priced_as_canonical() {
    let u = UsageBreakdown {
        output_tokens: 1000,
        ..Default::default()
    };
    let latest = pricing::compute_cost(ProviderId::Anthropic, "claude-3-5-sonnet-latest", u);
    let dated = pricing::compute_cost(ProviderId::Anthropic, "claude-3-5-sonnet-20241022", u);
    assert_eq!(latest, dated);
}

#[test]
fn all_models_has_five_entries() {
    let all = pricing::anthropic::all_models();
    assert_eq!(all.len(), 5);
    assert_eq!(all[0].0, "claude-3-5-sonnet-latest");
    assert_eq!(all[4].0, "claude-3-haiku-20240307");
}
