use potoo_pseint_interpreter::editor_expression;

fn selected(source: &str, marker: &str) -> (usize, usize) {
    let before = &source[..source.find(marker).expect("marker")];
    let line = before.chars().filter(|&c| c == '\n').count() + 1;
    let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
    (line, column)
}

#[test]
fn selects_native_statements_without_losing_original_text() {
    let source = "Algoritmo Aula\n Definir contador Como Entero\n contador <- 1 + 2; Escribir \"ação\"\n Leer contador\n Si contador < 3 Entonces\n  Escribir contador\n FinSi\nFinAlgoritmo";
    potoo_pseint_interpreter::check(source).expect("fixture must parse");
    let markers = [
        "contador <- 1",
        "Escribir \"ação\"",
        "Leer contador",
        "Si contador",
    ];
    for (marker, text, target) in [
        (markers[0], Some("1 + 2"), Some("contador")),
        (markers[1], Some("\"ação\""), None),
        (markers[2], None, Some("contador")),
        (markers[3], Some("contador < 3"), None),
    ] {
        let (line, column) = selected(source, marker);
        let result = editor_expression(source, line, column).expect(marker);
        assert_eq!(result.text.as_deref(), text, "{marker}");
        assert_eq!(result.target.as_deref(), target, "{marker}");
        if text == Some("1 + 2") {
            assert_eq!(result.integer_range, Some(0..1));
        } else if text == Some("\"ação\"") {
            assert_eq!(result.integer_range, None);
        }
    }
    assert!(editor_expression(source, 0, 0).is_none());
    assert!(editor_expression("incompleto", 1, 1).is_none());
}
