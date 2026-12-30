use potoo_pseint_interpreter::{SourceRegionKind, check, editor_expression, editor_regions};
#[test]
fn incomplete_program_exposes_statements_without_becoming_executable() {
    let source = "Algoritmo Demo\nDefinir a, b Como Entero\nLeer a, b\na <- 1 + 2\nEscribir a\n";
    assert!(check(source).is_err());
    assert_eq!(
        editor_expression(source, 3, 1).unwrap().target.as_deref(),
        Some("a, b")
    );
    let assignment = editor_expression(source, 4, 1).unwrap();
    assert_eq!(assignment.target.as_deref(), Some("a"));
    assert_eq!(assignment.text.as_deref(), Some("1 + 2"));
    assert_eq!(
        editor_expression(source, 5, 1).unwrap().text.as_deref(),
        Some("a")
    );
}
#[test]
fn bom_on_an_intermediate_line_does_not_shift_regions() {
    let source = "Algoritmo Demo\n\u{feff}Escribir \"abc\", 123\nFinAlgoritmo";
    let chars: Vec<_> = source.chars().collect();
    let regions = editor_regions(source, &|| false).unwrap();
    let region = regions
        .iter()
        .find(|r| r.kind == SourceRegionKind::Literal)
        .unwrap();
    assert_eq!(
        chars[region.range.clone()].iter().collect::<String>(),
        "\"abc\""
    );
}
#[test]
fn long_lines_keep_correct_token_positions() {
    let source = format!(
        "Escribir {}",
        (0..16_000)
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let tokens = potoo_pseint_interpreter::editor_tokens(&source, &|| false).unwrap();
    let chars: Vec<_> = source.chars().collect();
    assert_eq!(
        chars[tokens.last().unwrap().range.clone()]
            .iter()
            .collect::<String>(),
        "v15999"
    );
}
#[test]
fn unfinished_statements_are_inspectable_only_in_editor_mode() {
    let source =
        "Algoritmo Demo\nDefinir a Como Entero\nLeer a,\na <-\nEscribir a,\nEscribir\nLeer";
    assert!(check(source).is_err());
    assert_eq!(
        editor_expression(source, 3, 1).unwrap().target.as_deref(),
        Some("a,")
    );
    assert_eq!(
        editor_expression(source, 4, 1).unwrap().target.as_deref(),
        Some("a")
    );
    assert_eq!(editor_expression(source, 4, 1).unwrap().text, None);
    assert_eq!(
        editor_expression(source, 5, 1).unwrap().text.as_deref(),
        Some("a,")
    );
    assert!(editor_expression(source, 6, 1).is_some());
    assert!(editor_expression(source, 7, 1).is_some());
}
#[test]
#[ignore = "run explicitly in release to measure lexer scaling"]
fn long_line_lexing_scales_without_quadratic_growth() {
    use std::time::Instant;
    let measure = |n| {
        let source = format!(
            "Escribir {}",
            (0..n)
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>()
                .join(",")
        );
        let mut samples = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            std::hint::black_box(
                potoo_pseint_interpreter::editor_tokens(&source, &|| false).unwrap(),
            );
            samples.push(start.elapsed());
        }
        samples.sort();
        samples[2]
    };
    let small = measure(4_000);
    let large = measure(16_000);
    eprintln!("4k: {small:?}, 16k: {large:?}");
    assert!(large < small * 10, "unexpected scaling");
}
