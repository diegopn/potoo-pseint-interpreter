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
