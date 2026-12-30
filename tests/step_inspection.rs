use std::io::{self, Cursor};

use potoo_pseint_interpreter::{Host, Step, run_with_host};

#[test]
fn step_inspects_arrays_and_references_without_changing_execution() {
    struct Inspector {
        inspected_main: bool,
        inspected_routine: bool,
    }

    impl Host for Inspector {
        fn on_line(&mut self, step: &Step<'_>) -> io::Result<()> {
            if step.line == 9 {
                self.inspected_main = true;
                let array = step.variable("matriz", None).unwrap();
                assert_eq!(array.dimensions, [2, 3]);
                assert_eq!(array.value, None);
                assert_eq!(
                    step.variable("matriz", Some(&[2, 3]))
                        .unwrap()
                        .value
                        .as_deref(),
                    Some("7")
                );
                assert_eq!(step.variable("matriz", Some(&[1, 1])).unwrap().value, None);
                for index in [
                    &[][..],
                    &[0, 1],
                    &[1, 0],
                    &[3, 1],
                    &[1, 4],
                    &[1],
                    &[1, 2, 3],
                ] {
                    assert!(step.variable("matriz", Some(index)).is_none(), "{index:?}");
                }
                assert!(step.variable("inexistente", None).is_none());
                assert!(step.variable("escalar", Some(&[1])).is_none());
                assert_eq!(
                    step.variable("matriz", Some(&[2, 3]))
                        .unwrap()
                        .value
                        .as_deref(),
                    Some("7")
                );
            }
            if step.routine == "CAMBIAR" && step.line == 2 {
                self.inspected_routine = true;
                assert_eq!(step.call_depth, 1);
                assert!(step.variable("escalar", None).is_none());
                assert_eq!(
                    step.variable("elemento", None).unwrap().value.as_deref(),
                    Some("7")
                );
                assert!(step.variable("elemento", Some(&[1])).is_none());
                assert_eq!(step.variable("arreglo", None).unwrap().dimensions, [2, 3]);
                assert_eq!(
                    step.variable("arreglo", Some(&[2, 3]))
                        .unwrap()
                        .value
                        .as_deref(),
                    Some("7")
                );
                assert_eq!(
                    step.variable_by_key("arreglo", &["2", "3"])
                        .unwrap()
                        .value
                        .as_deref(),
                    Some("7")
                );
                assert!(step.variable_by_key("elemento", &["2", "3"]).is_none());
            }
            Ok(())
        }
    }

    let source = "SubProceso Cambiar(elemento Por Referencia, arreglo Por Referencia)\nelemento <- elemento + 1\nEscribir elemento\nFinSubProceso\nAlgoritmo Demo\nDimension matriz[2,3]\nmatriz[2,3] <- 7\nescalar <- 4\nCambiar(matriz[2,3], matriz)\nEscribir matriz[2,3], \":\", escalar\nFinAlgoritmo";
    let mut host = Inspector {
        inspected_main: false,
        inspected_routine: false,
    };
    let mut output = Vec::new();
    run_with_host(source, &mut Cursor::new([]), &mut output, &mut host).unwrap();
    assert!(host.inspected_main && host.inspected_routine);
    assert_eq!(output, b"8\n8:4\n");
}

#[test]
fn step_reads_exact_array_keys_without_collapsing_fractional_or_textual_indices() {
    struct Inspector {
        inspected: bool,
    }

    impl Host for Inspector {
        fn on_line(&mut self, step: &Step<'_>) -> io::Result<()> {
            if step.line == 7 {
                self.inspected = true;
                assert_eq!(
                    step.variable("datos", Some(&[1])).unwrap().value.as_deref(),
                    Some("10")
                );
                for (key, expected) in [("1", "10"), ("1.5", "20"), ("01", "30")] {
                    assert_eq!(
                        step.variable_by_key("datos", &[key])
                            .unwrap()
                            .value
                            .as_deref(),
                        Some(expected),
                        "{key}"
                    );
                }
                assert!(step.variable_by_key("datos", &["1.50"]).is_none());
                assert!(step.variable_by_key("datos", &["1", "2"]).is_none());
                assert!(step.variable_by_key("i", &["1"]).is_none());
                assert!(step.variable_by_key("missing", &["1"]).is_none());
            }
            Ok(())
        }
    }

    let source = "Algoritmo Claves\nDimension datos[2]\ndatos[1] <- 10\ndatos[1.5] <- 20\nLeer i\ndatos[i] <- 30\nEscribir datos[1], \":\", datos[1.5], \":\", datos[i]\nFinAlgoritmo";
    let mut host = Inspector { inspected: false };
    let mut output = Vec::new();
    run_with_host(source, &mut Cursor::new(b"01\n"), &mut output, &mut host).unwrap();
    assert!(host.inspected);
    assert_eq!(output, b"> 10:20:30\n");
}
