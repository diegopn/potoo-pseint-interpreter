use potoo_pseint_interpreter::{DiagnosticKind, check};

#[test]
fn check_reports_the_phase_and_preserves_the_message() {
    let cases = [
        ("Algoritmo Demo\n@\nFinAlgoritmo", DiagnosticKind::Lexical),
        (
            "Algoritmo Demo\nSi Verdadero Entonces\nFinAlgoritmo",
            DiagnosticKind::Syntax,
        ),
        (
            "Algoritmo Demo\nx <- 1 + Verdadero\nFinAlgoritmo",
            DiagnosticKind::Type,
        ),
        (
            "Algoritmo Demo\nDefinir Demo Como Entero\nFinAlgoritmo",
            DiagnosticKind::Semantic,
        ),
    ];
    for (source, expected) in cases {
        let error = check(source).unwrap_err();
        assert_eq!(error.kind, expected, "{source}: {error}");
        assert!(!error.message.is_empty());
        assert!(error.line > 0 && error.column > 0);
    }
}
