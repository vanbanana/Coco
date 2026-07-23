//! OpenAI pricing snapshot - break me when OpenAI changes the
//! price sheet at <https://openai.com/api/pricing/>.

use deepseek_core::pricing::{
    self,
    openai::{GPT_3_5_TURBO, GPT_4, GPT_4O, GPT_4O_MINI, GPT_4_TURBO, O1, O1_MINI, O3, O3_MINI},
    ProviderId, UsageBreakdown,
};

#[test]
fn matches_published_sheet_2026_07_24() {
    // GPT-4o: input $2.50/1M, cached input $1.25/1M (50%), output $10/1M.
    assert_eq!(GPT_4O.cache_read_per_m_usd, 1.25);
    assert_eq!(GPT_4O.cache_miss_per_m_usd, 2.5);
    assert_eq!(GPT_4O.cache_creation_per_m_usd, 0.0);
    assert_eq!(GPT_4O.output_per_m_usd, 10.0);
    assert_eq!(GPT_4O.context_window, 128_000);

    // GPT-4o-mini: input $0.15/1M, cached input $0.075/1M (50%), output $0.60/1M.
    assert_eq!(GPT_4O_MINI.cache_read_per_m_usd, 0.075);
    assert_eq!(GPT_4O_MINI.cache_miss_per_m_usd, 0.15);
    assert_eq!(GPT_4O_MINI.cache_creation_per_m_usd, 0.0);
    assert_eq!(GPT_4O_MINI.output_per_m_usd, 0.6);
    assert_eq!(GPT_4O_MINI.context_window, 128_000);

    // GPT-4 Turbo: input $10/1M, cached input $5/1M (50%), output $30/1M.
    assert_eq!(GPT_4_TURBO.cache_read_per_m_usd, 5.0);
    assert_eq!(GPT_4_TURBO.cache_miss_per_m_usd, 10.0);
    assert_eq!(GPT_4_TURBO.cache_creation_per_m_usd, 0.0);
    assert_eq!(GPT_4_TURBO.output_per_m_usd, 30.0);
    assert_eq!(GPT_4_TURBO.context_window, 128_000);

    // GPT-4 (8K legacy): no prompt caching - cached rate == input.
    assert_eq!(GPT_4.cache_read_per_m_usd, 30.0);
    assert_eq!(GPT_4.cache_miss_per_m_usd, 30.0);
    assert_eq!(GPT_4.cache_creation_per_m_usd, 0.0);
    assert_eq!(GPT_4.output_per_m_usd, 60.0);
    assert_eq!(GPT_4.context_window, 8_192);

    // GPT-3.5 Turbo (legacy): no prompt caching.
    assert_eq!(GPT_3_5_TURBO.cache_read_per_m_usd, 0.5);
    assert_eq!(GPT_3_5_TURBO.cache_miss_per_m_usd, 0.5);
    assert_eq!(GPT_3_5_TURBO.output_per_m_usd, 1.5);
    assert_eq!(GPT_3_5_TURBO.context_window, 16_385);

    // o1: input $15/1M, cached input $7.50/1M (50%), output $60/1M.
    assert_eq!(O1.cache_read_per_m_usd, 7.5);
    assert_eq!(O1.cache_miss_per_m_usd, 15.0);
    assert_eq!(O1.cache_creation_per_m_usd, 0.0);
    assert_eq!(O1.output_per_m_usd, 60.0);
    assert_eq!(O1.context_window, 200_000);

    // o1-mini: input $3/1M, cached input $1.50/1M (50%), output $12/1M.
    assert_eq!(O1_MINI.cache_read_per_m_usd, 1.5);
    assert_eq!(O1_MINI.cache_miss_per_m_usd, 3.0);
    assert_eq!(O1_MINI.output_per_m_usd, 12.0);
    assert_eq!(O1_MINI.context_window, 128_000);

    // o3: input $15/1M, cached input $7.50/1M (50%), output $60/1M.
    assert_eq!(O3.cache_read_per_m_usd, 7.5);
    assert_eq!(O3.cache_miss_per_m_usd, 15.0);
    assert_eq!(O3.output_per_m_usd, 60.0);
    assert_eq!(O3.context_window, 200_000);

    // o3-mini: input $3/1M, cached input $1.50/1M (50%), output $12/1M.
    assert_eq!(O3_MINI.cache_read_per_m_usd, 1.5);
    assert_eq!(O3_MINI.cache_miss_per_m_usd, 3.0);
    assert_eq!(O3_MINI.output_per_m_usd, 12.0);
    assert_eq!(O3_MINI.context_window, 200_000);
}

#[test]
fn openai_has_no_cache_creation_tier() {
    // OpenAI bills no separate cache-creation tier (unlike Anthropic).
    // Every record must leave cache_creation_per_m_usd at 0.0.
    for (_, p) in pricing::openai::all_models() {
        assert_eq!(
            p.cache_creation_per_m_usd, 0.0,
            "OpenAI model {:?} must not bill a cache-creation tier",
            p.label
        );
    }
}

#[test]
fn cached_input_is_half_of_standard_for_cacheable_models() {
    // For models that support prompt caching, cached input = 50% of standard
    // input. Legacy models (gpt-4, gpt-3.5-turbo) skip caching so their
    // cached rate equals the standard rate - excluded here.
    let cacheable: &[&deepseek_core::pricing::ModelPricing] = &[
        &GPT_4O,
        &GPT_4O_MINI,
        &GPT_4_TURBO,
        &O1,
        &O1_MINI,
        &O3,
        &O3_MINI,
    ];
    for p in cacheable {
        assert!(
            (p.cache_read_per_m_usd - 0.5 * p.cache_miss_per_m_usd).abs() < 1e-9,
            "{}: cached {} != 0.5 * input {}",
            p.label,
            p.cache_read_per_m_usd,
            p.cache_miss_per_m_usd
        );
    }
}

#[test]
fn known_models_resolve_some() {
    for (id, _) in pricing::openai::all_models() {
        assert!(
            pricing::openai::pricing_for(id).is_some(),
            "{id} should resolve"
        );
    }
    // Spot-check the primary ids the task requires.
    assert!(pricing::openai::pricing_for("gpt-4o").is_some());
    assert!(pricing::openai::pricing_for("gpt-4o-mini").is_some());
    assert!(pricing::openai::pricing_for("gpt-4-turbo").is_some());
    assert!(pricing::openai::pricing_for("gpt-4").is_some());
    assert!(pricing::openai::pricing_for("gpt-3.5-turbo").is_some());
    assert!(pricing::openai::pricing_for("o1").is_some());
    assert!(pricing::openai::pricing_for("o1-mini").is_some());
    assert!(pricing::openai::pricing_for("o3").is_some());
    assert!(pricing::openai::pricing_for("o3-mini").is_some());
}

#[test]
fn unknown_model_returns_none() {
    assert!(pricing::openai::pricing_for("gpt-99-not-real").is_none());
}

#[test]
fn dispatch_via_provider_id_returns_openai_table() {
    // The top-level dispatch must route ProviderId::Openai to this table.
    let p = pricing::context_window(ProviderId::Openai, "gpt-4o");
    assert_eq!(p, 128_000);
    // Unknown OpenAI model falls back to the safe default window, not 0.
    assert_eq!(pricing::context_window(ProviderId::Openai, "ghost"), 131_072);
}

#[test]
fn unknown_model_returns_zero_cost() {
    let u = UsageBreakdown {
        output_tokens: 1000,
        ..Default::default()
    };
    assert_eq!(
        pricing::compute_cost(ProviderId::Openai, "ghost-model-9000", u),
        0.0
    );
}

#[test]
fn gpt_4o_typical_request_arithmetic() {
    // 1M cache_read + 1M cache_miss + 1M output, no cache creation.
    // cost = 1.25 + 2.5 + 10.0 = 13.75
    let u = UsageBreakdown {
        cache_read_tokens: 1_000_000,
        cache_miss_tokens: 1_000_000,
        cache_creation_tokens: 0,
        output_tokens: 1_000_000,
    };
    let c = pricing::compute_cost(ProviderId::Openai, "gpt-4o", u);
    let expected = GPT_4O.cache_read_per_m_usd
        + GPT_4O.cache_miss_per_m_usd
        + GPT_4O.output_per_m_usd;
    assert!((c - expected).abs() < 1e-9, "cost = {c}, expected {expected}");
    assert!(c > 0.0, "cost must be non-zero for a known model");
}

#[test]
fn cache_savings_typical_request() {
    // 1M cache hits on gpt-4o: savings = (2.5 - 1.25) * 1.0 = $1.25
    let s = pricing::cache_savings_usd(ProviderId::Openai, "gpt-4o", 1_000_000);
    assert!((s - 1.25).abs() < 1e-9, "savings = {s}");
}

#[test]
fn aliases_priced_as_canonical() {
    let u = UsageBreakdown {
        output_tokens: 1000,
        ..Default::default()
    };
    let turbo = pricing::compute_cost(ProviderId::Openai, "gpt-4-turbo", u);
    let preview = pricing::compute_cost(ProviderId::Openai, "gpt-4-turbo-preview", u);
    assert_eq!(turbo, preview);
}

#[test]
fn all_models_has_nine_entries() {
    let all = pricing::openai::all_models();
    assert_eq!(all.len(), 9);
    assert_eq!(all[0].0, "gpt-4o");
    assert_eq!(all[8].0, "o3-mini");
}
