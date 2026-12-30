use std::io::{self, Cursor, Write};

use potoo_pseint_interpreter::{Host, Step, check, run, run_with_host};

const COUNT_PROGRAM: &str = r#"
Algoritmo Cuenta
    Definir limite, contador Como Enteros
    Escribir "Ingrese un límite:"
    Leer limite
    contador <- 1
    Mientras contador <= limite Hacer
        Si contador MOD 2 = 0 Entonces
            Escribir contador, " es par"
        Sino
            Escribir contador, " es impar"
        Fin Si
        contador <- contador + 1
    Fin Mientras
FinAlgoritmo
"#;

#[test]
fn check_accepts_the_cli_documentation_program_without_running_it() {
    check(COUNT_PROGRAM).unwrap();
}

#[test]
fn run_routes_input_and_executes_nested_conditions_and_loops() {
    let mut input = Cursor::new("2\n");
    let mut output = Vec::new();

    run(COUNT_PROGRAM, &mut input, &mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "Ingrese un límite:\n> 1 es impar\n2 es par\n"
    );
}

#[test]
fn host_observes_the_current_variable_before_the_statement_runs() {
    #[derive(Default)]
    struct Inspector {
        observed: Option<(usize, Option<String>)>,
        variables: Vec<(String, Option<String>)>,
    }

    impl Host for Inspector {
        fn on_line(&mut self, step: &Step<'_>) -> io::Result<()> {
            if step.line == 4 {
                self.observed = Some((
                    step.line,
                    step.variable("total", None).and_then(|v| v.value),
                ));
                self.variables = step
                    .variables()
                    .into_iter()
                    .map(|(name, variable)| (name, variable.value))
                    .collect();
            }
            Ok(())
        }
    }

    let source =
        "Algoritmo Demo\nDefinir total Como Entero\ntotal <- 6\nEscribir total\nFinAlgoritmo";
    let mut input = Cursor::new(Vec::new());
    let mut output = Vec::new();
    let mut host = Inspector::default();

    run_with_host(source, &mut input, &mut output, &mut host).unwrap();

    assert_eq!(host.observed, Some((4, Some("6".to_owned()))));
    assert!(
        host.variables
            .contains(&("TOTAL".to_owned(), Some("6".to_owned())))
    );
    assert_eq!(String::from_utf8(output).unwrap(), "6\n");
}

#[test]
fn check_reports_source_coordinates_for_invalid_structure() {
    let diagnostic = check("Algoritmo Demo\nSi Verdadero Entonces\nFinAlgoritmo").unwrap_err();

    assert_eq!(diagnostic.line, 3);
    assert!(diagnostic.column > 0);
}

#[test]
fn check_reports_the_source_position_when_control_flow_exceeds_the_nesting_limit() {
    let mut source = String::from("Algoritmo Anidado\n");
    for _ in 0..65 {
        source.push_str("Si Verdadero Entonces\n");
    }
    source.push_str("Escribir 1\n");
    for _ in 0..65 {
        source.push_str("FinSi\n");
    }
    source.push_str("FinAlgoritmo\n");

    let diagnostic = check(&source).expect_err("excessive block nesting should be rejected");

    assert!(diagnostic.message.contains("límite de anidamiento"));
    assert!(diagnostic.line > 0);
    assert!(diagnostic.column > 0);
}

#[test]
fn convertir_a_numero_matches_the_reference_decimal_format() {
    for value in ["1e2", "e1", "1e", "1e+", "--1", "1.2.3", " 1"] {
        let source =
            format!("Algoritmo Demo\nEscribir ConvertirANumero(\"{value}\")\nFinAlgoritmo");
        let mut input = Cursor::new(Vec::new());
        let mut output = Vec::new();
        let diagnostic = run(&source, &mut input, &mut output).unwrap_err();
        assert!(diagnostic.message.contains("no representa un número"));
    }
    let source = "Algoritmo Demo\nEscribir ConvertirANumero(\"\"), \":\", ConvertirANumero(\".\"), \":\", ConvertirANumero(\"-\"), \":\", ConvertirANumero(\"-12.5\")\nFinAlgoritmo";
    let mut output = Vec::new();
    run(source, &mut Cursor::new(Vec::new()), &mut output).unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), "0:0:0:-12.5\n");
}

#[test]
fn default_host_decodes_latin1_runtime_input_as_unicode() {
    let source =
        "Algoritmo Eco\nDefinir texto Como Caracter\nLeer texto\nEscribir texto\nFinAlgoritmo";
    let mut input = Cursor::new(b"ni\xf1o\n".to_vec());
    let mut output = Vec::new();

    run(source, &mut input, &mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "> niño\n");
}

#[test]
fn output_flushes_once_after_a_statement_with_multiple_expressions() {
    #[derive(Default)]
    struct CountingWriter {
        bytes: Vec<u8>,
        flushes: usize,
    }

    impl Write for CountingWriter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.bytes.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    let source = "Algoritmo Salida\nEscribir 1, \":\", 2, \":\", 3, \":\", 4\nFinAlgoritmo";
    let mut input = Cursor::new(Vec::new());
    let mut output = CountingWriter::default();

    run(source, &mut input, &mut output).unwrap();

    assert_eq!(output.bytes, b"1:2:3:4\n");
    assert_eq!(output.flushes, 1);
}

#[test]
fn disabled_line_events_skip_snapshot_work() {
    #[derive(Default)]
    struct SilentHost {
        callbacks: usize,
    }

    impl Host for SilentHost {
        fn line_events_enabled(&self) -> bool {
            false
        }

        fn on_line(&mut self, _step: &Step<'_>) -> io::Result<()> {
            self.callbacks += 1;
            Ok(())
        }
    }

    let source = "Algoritmo SinEventos\ntotal <- 0\nMientras total < 3 Hacer\ntotal <- total + 1\nFin Mientras\nEscribir total\nFinAlgoritmo";
    let mut input = Cursor::new(Vec::new());
    let mut output = Vec::new();
    let mut host = SilentHost::default();

    run_with_host(source, &mut input, &mut output, &mut host).unwrap();

    assert_eq!(host.callbacks, 0);
    assert_eq!(String::from_utf8(output).unwrap(), "3\n");
}

#[test]
fn declaration_after_read_of_an_uninitialized_variable_is_rejected() {
    let source = "Algoritmo prueba\nEscribir a\nDefinir a Como Entero\nFinAlgoritmo";
    let mut output = Vec::new();
    let error = run(source, &mut Cursor::new(""), &mut output).unwrap_err();
    assert!(error.message.contains("ya estaba definida"));
}

#[test]
fn read_values_follow_reference_classification() {
    // PSeInt 20220506, default profile, Linux. Values were checked with --noinput.
    let cases = [
        ("Real", "01", "1"),
        ("Real", "1.0", "1"),
        ("Real", "1.5", "1.5"),
        ("Real", "+", "0"),
        ("Real", "-.", "0"),
        ("Real", "", "0"),
        ("Real", "verdadero", "0"),
        ("Entero", "falso", "0"),
        ("Entero", "2147483648", "2147483648"),
        ("Entero", "-2147483649", "-2147483649"),
        ("Logico", "V", "VERDADERO"),
        ("Logico", "0", "FALSO"),
        ("Caracter", "01", "01"),
        ("Caracter", "1e2", "1e2"),
    ];
    for (ty, input, expected) in cases {
        let source =
            format!("Algoritmo Prueba\nDefinir x Como {ty}\nLeer x\nEscribir x\nFinAlgoritmo");
        let mut output = Vec::new();
        run(&source, &mut Cursor::new(format!("{input}\n")), &mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            format!("> {expected}\n"),
            "{ty}, {input:?}"
        );
    }
}

#[test]
fn read_values_respect_context_and_report_invalid_numeric_input() {
    let inferred = "Algoritmo Prueba\nLeer x\nEscribir x + 1\nFinAlgoritmo";
    for (input, expected) in [("01", "2"), ("verdadero", "1"), ("falso", "1")] {
        let mut output = Vec::new();
        run(
            inferred,
            &mut Cursor::new(format!("{input}\n")),
            &mut output,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            format!("> {expected}\n")
        );
    }

    let integer = "Algoritmo Prueba\nDefinir x Como Entero\nLeer x\nEscribir x\nFinAlgoritmo";
    for input in ["1e2", "abc.", "1.2.3", " 1"] {
        let error = run(
            integer,
            &mut Cursor::new(format!("{input}\n")),
            &mut Vec::new(),
        )
        .unwrap_err();
        assert_eq!(error.message, "No coinciden los tipos.", "{input:?}");
    }
    let error = run(integer, &mut Cursor::new("1.0\n"), &mut Vec::new()).unwrap_err();
    assert!(error.message.contains("debe ser un entero"));
}

#[test]
fn rejects_scientific_numeric_literals() {
    for literal in ["1e2", "1e-2", "1E+2", "1.2e3", ".5e-2"] {
        let source = format!("Algoritmo Prueba\nEscribir {literal}\nFinAlgoritmo");
        let diagnostic = run(&source, &mut Cursor::new(Vec::new()), &mut Vec::new()).unwrap_err();
        assert!(
            diagnostic.message.contains("notación científica"),
            "{literal}"
        );
        assert_eq!(diagnostic.line, 2);
    }
    let mut output = Vec::new();
    run(
        "Algoritmo Prueba\nEscribir 100, \":\", 0.01, \":\", 10^2\nFinAlgoritmo",
        &mut Cursor::new(Vec::new()),
        &mut output,
    )
    .unwrap();
    assert_eq!(output, b"100:0.01:100\n");
}
