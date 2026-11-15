//! Property tests: decoding never panics, and valid records round trip.
use proptest::collection::vec;
use proptest::option::of;
use proptest::prelude::*;
use registry_core::*;

fn aid() -> impl Strategy<Value = AccountId> {
    any::<[u8; 32]>().prop_map(AccountId)
}

fn kind() -> impl Strategy<Value = Kind> {
    prop_oneof![Just(Kind::Deployer), Just(Kind::ThirdParty)]
}

fn build() -> impl Strategy<Value = BuildConfig> {
    (".{0,20}", ".{0,20}", ".{0,20}", ".{0,20}", any::<bool>()).prop_map(
        |(builder, manifest_path, bin, features, locked)| BuildConfig {
            builder,
            manifest_path,
            bin,
            features,
            locked,
        },
    )
}

fn entry() -> impl Strategy<Value = Entry> {
    let ids = (kind(), aid(), any::<[u8; 32]>(), aid(), any::<[u8; 32]>());
    let text = (
        ".{0,20}",
        ".{0,20}",
        ".{0,20}",
        ".{0,40}",
        vec(".{0,10}", 0..4),
        ".{0,20}",
    );
    let src = (
        ".{0,20}",
        ".{0,20}",
        of(".{0,20}"),
        of(any::<[u8; 32]>()),
        build(),
    );
    let nums = (any::<u64>(), any::<u64>(), any::<u32>(), any::<u64>());
    let links = (of(aid()), of(aid()), of(aid()));
    let listing = (".{0,20}", any::<[u8; 32]>());
    (ids, text, src, nums, links, listing).prop_map(|(i, t, s, n, l, li)| Entry {
        layout: LAYOUT,
        kind: i.0,
        program: i.1,
        image_id: i.2,
        author: i.3,
        idl_sha256: i.4,
        listing_cid: li.0,
        listing_sha256: li.1,
        name: t.0,
        version: t.1,
        author_label: t.2,
        description: t.3,
        tags: t.4,
        idl_cid: t.5,
        source_url: s.0,
        source_commit: s.1,
        source_cid: s.2,
        source_sha256: s.3,
        build: s.4,
        registered_at_ms: n.0,
        updated_at_ms: n.1,
        revision: n.2,
        seq: n.3,
        prev_global: l.0,
        prev_by_author: l.1,
        prev_third_party: l.2,
    })
}

fn state() -> impl Strategy<Value = State> {
    let account = (
        of(entry()),
        of(aid()),
        any::<u32>(),
        of(aid()),
        any::<u32>(),
    )
        .prop_map(
            |(canonical, tp_head, tp_count, author_head, author_count)| {
                State::Account(AccountRecord {
                    layout: LAYOUT,
                    canonical,
                    tp_head,
                    tp_count,
                    author_head,
                    author_count,
                })
            },
        );
    let root = (of(aid()), any::<u64>()).prop_map(|(head, count)| {
        State::Root(Root {
            layout: LAYOUT,
            head,
            count,
        })
    });
    prop_oneof![account, entry().prop_map(State::ThirdParty), root]
}

proptest! {
    #[test]
    fn decode_never_panics_on_arbitrary_bytes(b in vec(any::<u8>(), 0..512)) {
        let _ = decode_record(&b);
    }

    #[test]
    fn decode_never_panics_with_a_valid_tag_and_layout(tag in 0u8..3, rest in vec(any::<u8>(), 0..512)) {
        let mut b = vec![tag, LAYOUT];
        b.extend(rest);
        let _ = decode_record(&b);
    }

    #[test]
    fn valid_records_round_trip(s in state()) {
        prop_assert_eq!(decode_record(&encode_record(&s)), Ok(s));
    }

    #[test]
    fn truncated_or_extended_records_are_refused(s in state(), cut in 1usize..8, extra in any::<u8>()) {
        let b = encode_record(&s);
        prop_assert!(decode_record(&b[..b.len().saturating_sub(cut)]).is_err());
        let mut longer = b;
        longer.push(extra);
        prop_assert!(decode_record(&longer).is_err());
    }
}
