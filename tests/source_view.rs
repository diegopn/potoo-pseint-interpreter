use potoo_pseint_interpreter::{DiagnosticKind, source_view};

#[test]
fn views_follow_native_quotes_comments_and_unicode_positions() {
    let source = "\u{feff}Escribir 'ação // literal' // comentário\r\nLeer x\n";
    let visible = source_view(source, true).unwrap();
    let masked = source_view(source, false).unwrap();
    assert!(visible.contains("'ação // literal'"));
    assert!(!visible.contains("comentário"));
    assert!(!masked.contains("literal"));
    assert!(masked.contains("Leer x"));
    assert_eq!(masked.chars().count(), source.chars().count());
    assert_eq!(masked.lines().count(), source.lines().count());
}

#[test]
fn incomplete_literals_report_the_native_lexical_error() {
    let error = source_view("Escribir 'abierto", false).unwrap_err();
    assert_eq!((error.line, error.column), (1, 10));
    assert_eq!(error.kind, DiagnosticKind::Lexical);
}
