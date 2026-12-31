use potoo_pseint_interpreter::{SourceRegionKind, editor_regions};

#[test]
fn reports_native_regions_in_unicode_and_incomplete_source() {
    let source = "á <- 'β//γ' // comentário\n@ 'aberto\n// fim";
    let characters = source.chars().collect::<Vec<_>>();
    let regions = editor_regions(source, &|| false).unwrap();
    let text = regions
        .iter()
        .map(|region| characters[region.range.clone()].iter().collect::<String>())
        .collect::<Vec<_>>();
    assert_eq!(text, ["'β//γ'", "// comentário", "'aberto", "// fim"]);
    assert_eq!(
        regions.iter().map(|region| region.kind).collect::<Vec<_>>(),
        [
            SourceRegionKind::Literal,
            SourceRegionKind::Comment,
            SourceRegionKind::Literal,
            SourceRegionKind::Comment
        ]
    );
    assert_eq!(
        regions
            .iter()
            .map(|region| region.closed)
            .collect::<Vec<_>>(),
        [true, false, false, false]
    );
    assert!(editor_regions(source, &|| true).is_none());
}

#[test]
fn recovers_regions_after_invalid_characters_and_preserves_bom_offsets() {
    use potoo_pseint_interpreter::{SourceRegionKind, editor_regions};
    let source = "@ \"ação\" // fim\n@ \"aberto";
    let regions = editor_regions(source, &|| false).unwrap();
    assert_eq!(regions.len(), 3);
    assert_eq!(
        (regions[0].kind, regions[0].closed),
        (SourceRegionKind::Literal, true)
    );
    assert_eq!(regions[1].kind, SourceRegionKind::Comment);
    assert!(!regions[2].closed);
    assert!(editor_regions(source, &|| true).is_none());
    let bom = editor_regions("\u{feff}\u{feff}'a", &|| false).unwrap();
    assert_eq!(bom[0].range, 1..3);
}

#[test]
fn leading_bom_keeps_unicode_offsets_and_recovers_after_invalid_tokens() {
    let source = "\u{feff}@a@b \"ação\" // fim\n@ \"aberto";
    let characters: Vec<_> = source.chars().collect();
    let regions = editor_regions(source, &|| false).unwrap();
    let text: Vec<String> = regions
        .iter()
        .map(|region| characters[region.range.clone()].iter().collect())
        .collect();
    assert_eq!(text, ["\"ação\"", "// fim", "\"aberto"]);
    assert_eq!(
        regions
            .iter()
            .map(|region| region.closed)
            .collect::<Vec<_>>(),
        [true, false, false]
    );
}

#[test]
fn cancellation_interrupts_single_long_tokens() {
    use std::cell::Cell;

    for source in [
        format!("\"{}\"", "á".repeat(100_000)),
        "a".repeat(100_000),
        "1".repeat(100_000),
        format!("1e{}", "1".repeat(100_000)),
    ] {
        let calls = Cell::new(0);
        let cancelled = || {
            calls.set(calls.get() + 1);
            calls.get() >= 4
        };
        assert!(editor_regions(&source, &cancelled).is_none());
    }
}
