//! Verify the manifest-only configuration patch with the host's serde_json.
use twitter_text_config::{Configuration, V1_JSON, V2_JSON, V3_JSON, V4_JSON};

#[test]
fn vendored_configuration_data_roundtrips_without_changing_weight_rules() {
    for (version, source) in [(1, V1_JSON), (2, V2_JSON), (3, V3_JSON), (4, V4_JSON)] {
        let config: Configuration = serde_json::from_str(source).unwrap();
        assert_eq!(config.version, version);
        let encoded = serde_json::to_string(&config).unwrap();
        let decoded: Configuration = serde_json::from_str(&encoded).unwrap();
        assert_eq!(config, decoded, "configuration v{version}");
    }
    let v3: Configuration = serde_json::from_str(V3_JSON).unwrap();
    assert_eq!(&v3, twitter_text_config::config_v3());
    assert_eq!(v3.max_weighted_tweet_length, 280);
    assert_eq!(v3.transformed_url_length, 23);
    assert_eq!(v3.scale, 100);
    assert_eq!(v3.default_weight, 200);
    assert!(v3.emoji_parsing_enabled);
}

#[test]
fn v3_counting_keeps_nfc_emoji_and_url_contract_with_host_json_dependency() {
    let config = twitter_text_config::config_v3();
    for (text, expected) in [
        ("Short post 👩‍💻 e\u{301}", 15),
        ("https://example.com/this-is-a-long-path?q=abcdef 👨‍👩‍👧‍👦", 26),
        ("中文", 4),
        ("e\u{301}", 1),
    ] {
        assert_eq!(
            twitter_text::parse(text, config, true).weighted_length,
            expected
        );
    }
}
