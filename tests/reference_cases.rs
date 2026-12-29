//! Recorded with PSeInt 20220506, default profile, Linux x86_64.
//! Source revision 5ee1dc260181191e1cfa83fe02726f6812f6481c.
//! Replay the reference with the ignored test and PSEINT_REFERENCE.

use std::io::{self, BufRead, Cursor, Write};

use potoo_pseint_interpreter::{Host, run_with_host};

#[derive(Clone, Copy)]
enum Local {
    Matches,
    Error(&'static str),
    Extension(&'static str),
}

#[derive(Clone, Copy)]
struct ReferenceError {
    phase: &'static str,
    code: u16,
    line: usize,
}

struct Case {
    id: &'static str,
    body: &'static str,
    routine: &'static str,
    input: Option<&'static str>,
    stdout: &'static str,
    error: Option<ReferenceError>,
    local: Local,
}

impl Case {
    const fn input(mut self, input: &'static str) -> Self {
        self.input = Some(input);
        self
    }

    const fn routine(mut self, routine: &'static str) -> Self {
        self.routine = routine;
        self
    }

    fn source(&self) -> String {
        format!(
            "{}Algoritmo Prueba\n{}\nFinAlgoritmo\n",
            self.routine, self.body
        )
    }

    fn reference_stdout(&self) -> String {
        let mut output = self.stdout.to_owned();
        if let Some(error) = self.error {
            output.push_str(&format!(
                "=== Line {}: {} {}\n",
                error.line, error.phase, error.code
            ));
        }
        output
    }
}

const fn ok(id: &'static str, body: &'static str, stdout: &'static str) -> Case {
    Case {
        id,
        body,
        routine: "",
        input: None,
        stdout,
        error: None,
        local: Local::Matches,
    }
}

const fn error(
    id: &'static str,
    body: &'static str,
    stdout: &'static str,
    phase: &'static str,
    code: u16,
    line: usize,
    local: Local,
) -> Case {
    Case {
        id,
        body,
        routine: "",
        input: None,
        stdout,
        error: Some(ReferenceError { phase, code, line }),
        local,
    }
}

const INCREMENT: &str =
    "Funcion r <- Siguiente(x Por Referencia)\nx <- x + 1\nr <- x\nFinFuncion\n";

const CASES: &[Case] = &[
    ok("D01-draw", "Escribir Azar(100)", "86\n"),
    ok(
        "D01-multiple",
        "Escribir Azar(100), \" \", Aleatorio(-10,10), \" \", Azar(100)",
        "15 -2 35\n",
    ),
    ok("D01-assignment", "x <- Azar(100)\nEscribir x", "86\n"),
    error(
        "D02-read",
        "Escribir a\nDefinir a Como Entero\nEscribir a",
        "0\n",
        "ExeError",
        124,
        3,
        Local::Error("ya estaba definida"),
    ),
    error(
        "D02-assignment",
        "a <- 1\nDefinir a Como Entero",
        "",
        "ExeError",
        124,
        3,
        Local::Error("ya estaba definida"),
    ),
    ok(
        "D02-unreached",
        "Si Falso Entonces\nEscribir a\nFinSi\nDefinir a Como Entero\nEscribir a",
        "0\n",
    ),
    ok(
        "D03-decimal",
        "Escribir ConvertirANumero(\"\"), \":\", ConvertirANumero(\".\"), \":\", ConvertirANumero(\"-12.5\")",
        "0:0:-12.5\n",
    ),
    error(
        "D03-exponent",
        "Escribir ConvertirANumero(\"1e2\")",
        "",
        "SynError",
        311,
        2,
        Local::Error("no representa un número"),
    ),
    error(
        "D03-space",
        "Escribir ConvertirANumero(\" 1\")",
        "",
        "SynError",
        311,
        2,
        Local::Error("no representa un número"),
    ),
    ok(
        "D04-leading-zero",
        "Definir x Como Real\nLeer x\nEscribir x",
        "> 01\n1\n",
    )
    .input("01"),
    ok(
        "D04-empty",
        "Definir x Como Real\nLeer x\nEscribir x",
        "> \n0\n",
    )
    .input(""),
    ok(
        "D04-logic",
        "Definir x Como Real\nLeer x\nEscribir x",
        "> verdadero\n0\n",
    )
    .input("verdadero"),
    ok(
        "D04-sign",
        "Definir x Como Real\nLeer x\nEscribir x",
        "> -.\n0\n",
    )
    .input("-."),
    ok(
        "D04-text",
        "Definir x Como Caracter\nLeer x\nEscribir x",
        "> 1e2\n1e2\n",
    )
    .input("1e2"),
    ok("D04-inferred", "Leer x\nEscribir x + 1", "> verdadero\n1\n").input("verdadero"),
    error(
        "D04-exponent",
        "Definir x Como Real\nLeer x\nEscribir x",
        "> 1e2\n",
        "ExeError",
        120,
        3,
        Local::Error("No coinciden los tipos"),
    )
    .input("1e2"),
    error(
        "D04-integer",
        "Definir x Como Entero\nLeer x\nEscribir x",
        "> 1.0\n",
        "ExeError",
        313,
        3,
        Local::Error("debe ser un entero"),
    )
    .input("1.0"),
    ok(
        "H01-limits",
        concat!(
            "Escribir Trunc(2147483646), \":\", Redon(2147483646.5)\n",
            "Escribir Trunc(2147483647), \":\", Redon(2147483647.5)\n",
            "Escribir Trunc(2147483648), \":\", Redon(2147483648)\n",
            "Escribir Trunc(-2147483648), \":\", Redon(-2147483648)\n",
            "Escribir Trunc(-2147483649), \":\", Redon(-2147483649)\n",
            "Escribir Trunc(10^400), \":\", Redon(10^400)\n",
            "Escribir Trunc(-(10^400)), \":\", Redon(-(10^400))"
        ),
        concat!(
            "2147483646:2147483647\n",
            "-2147483648:-2147483648\n",
            "-2147483647:-2147483648\n",
            "2147483647:-2147483648\n",
            "2147483647:-2147483648\n",
            "-2147483647:-2147483648\n",
            "2147483647:-2147483648\n"
        ),
    ),
    ok(
        "H01-rounding",
        concat!(
            "Escribir Trunc(1.999999999999), \":\", Redon(0.49999999999999994)\n",
            "Escribir Trunc(-1.999999999999), \":\", Redon(-0.49999999999999994)\n",
            "Escribir Trunc(1.9999999999), \":\", Redon(-1.5)"
        ),
        "2:1\n-2:-1\n1:-2\n",
    ),
    ok(
        "H02-keys",
        concat!(
            "Dimension datos[2]\n",
            "datos[1] <- 10\n",
            "datos[1.5] <- 20\n",
            "Leer i\n",
            "datos[i] <- 30\n",
            "datos[2.9] <- 40\n",
            "Escribir datos[1],\":\",datos[1.5],\":\",datos[i],\":\",datos[2.9],\":\",datos[2]"
        ),
        "> 01\n10:20:30:40:0\n",
    )
    .input("01"),
    error(
        "H02-index-low",
        "Dimension datos[2]\ndatos[0.9] <- 4",
        "",
        "ExeError",
        303,
        3,
        Local::Error("fuera de rango"),
    ),
    error(
        "H02-index-high",
        "Dimension datos[2]\ndatos[3.1] <- 4",
        "",
        "ExeError",
        303,
        3,
        Local::Error("fuera de rango"),
    ),
    ok(
        "H02-for",
        concat!(
            "Para i <- 3 Hasta 1 Hacer\nEscribir i\nFinPara\nEscribir i\n",
            "Para j <- 1 Hasta 3 Hacer\nEscribir j\nFinPara\nEscribir j"
        ),
        "3\n2\n1\n0\n1\n2\n3\n4\n",
    ),
    ok(
        "H02-for-explicit-step",
        "Para i <- 3 Hasta 1 Con Paso 1 Hacer\nEscribir i\nFinPara\nEscribir i",
        "3\n",
    ),
    ok(
        "H02-colloquial-spacing",
        concat!(
            "Par <- 3\n",
            "Escribir 3 Es Par,\":\",(3 Es Par),\":\",(3 Es Par ),\":\",",
            "(3 No Es Par),\":\",(2 Es Entero),\":\",(2 Es Entero ),\":\",",
            "(2 Es Positivo),\":\",(2 Es Positivo )"
        ),
        "FALSO:VERDADERO:FALSO:FALSO:FALSO:VERDADERO:FALSO:VERDADERO\n",
    ),
    ok(
        "H02-colloquial-signed",
        "Escribir -3 Es Impar,\":\",-2 Es Par,\":\",-4 Es Multiplo De 2,\":\",1.5 Es Entero,\":\",2 Es Entero",
        "FALSO:VERDADERO:VERDADERO:FALSO:VERDADERO\n",
    ),
    ok(
        "H02-switch-selector",
        concat!(
            "x <- 0\nSegun Siguiente(x) Hacer\n",
            "1: Escribir \"uno\"\n3: Escribir \"tres\"\n",
            "De Otro Modo: Escribir \"otro\"\nFinSegun\nEscribir x"
        ),
        "tres\n3\n",
    )
    .routine(INCREMENT),
    ok(
        "H02-switch-label",
        concat!(
            "x <- 0\nSegun 3 Hacer\n",
            "Siguiente(x), Siguiente(x): Escribir \"dos\"\n",
            "3: Escribir \"tres\"\nDe Otro Modo: Escribir \"otro\"\nFinSegun\nEscribir x"
        ),
        "tres\n4\n",
    )
    .routine(INCREMENT),
    ok(
        "H02-integer-effects",
        "x <- 0\nEscribir Siguiente(x) Es Entero,\":\",x",
        "FALSO:2\n",
    )
    .routine(INCREMENT),
    // The local parser deliberately accepts these extensions until the profile changes.
    error(
        "E01-positive",
        "Escribir 1e2",
        "",
        "SynError",
        238,
        2,
        Local::Extension("100\n"),
    ),
    error(
        "E01-negative",
        "Escribir 1e-2",
        "",
        "SynError",
        238,
        2,
        Local::Extension("0.01\n"),
    ),
    ok("E01-decimal", "Escribir 10, \":\", 1.25", "10:1.25\n"),
    error(
        "E02-add",
        "Escribir 3+-2",
        "",
        "SynError",
        235,
        2,
        Local::Extension("1\n"),
    ),
    error(
        "E02-double",
        "Escribir 3++2",
        "",
        "SynError",
        235,
        2,
        Local::Extension("5\n"),
    ),
    error(
        "E02-multiply",
        "Escribir 3*+2",
        "",
        "SynError",
        235,
        2,
        Local::Extension("6\n"),
    ),
    error(
        "E02-power",
        "Escribir 2^-2",
        "",
        "SynError",
        235,
        2,
        Local::Extension("0.25\n"),
    ),
    ok("E02-parentheses", "Escribir 2^(-2)", "0.25\n"),
];

struct ReferenceHost;

impl Host for ReferenceHost {
    fn random_seed(&mut self) -> u32 {
        1
    }

    fn read_line(
        &mut self,
        input: &mut dyn BufRead,
        output: &mut dyn Write,
        line: &mut String,
    ) -> io::Result<usize> {
        let count = input.read_line(line)?;
        output.write_all(line.as_bytes())?;
        Ok(count)
    }
}

#[test]
fn recorded_reference_cases() {
    for case in CASES {
        let input = case
            .input
            .map_or_else(String::new, |value| format!("{value}\n"));
        let mut output = Vec::new();
        let result = run_with_host(
            &case.source(),
            &mut Cursor::new(input),
            &mut output,
            &mut ReferenceHost,
        );
        let output = String::from_utf8(output).unwrap();
        match case.local {
            Local::Matches => {
                assert!(case.error.is_none(), "{}", case.id);
                result.unwrap_or_else(|error| panic!("{}: {error}", case.id));
                assert_eq!(output, case.stdout, "{}", case.id);
            }
            Local::Error(message) => {
                assert!(case.error.is_some(), "{}", case.id);
                let diagnostic = result.expect_err(case.id);
                assert_eq!(diagnostic.line, case.error.unwrap().line, "{}", case.id);
                assert!(
                    diagnostic.message.contains(message),
                    "{}: {diagnostic}",
                    case.id
                );
                assert_eq!(output, case.stdout, "{}", case.id);
            }
            Local::Extension(expected) => {
                assert!(case.error.is_some(), "{}", case.id);
                result.unwrap_or_else(|error| panic!("{}: {error}", case.id));
                assert_eq!(output, expected, "{}", case.id);
            }
        }
    }
}

#[test]
#[ignore = "requires PSEINT_REFERENCE pointing to the pinned Linux executable"]
fn replay_pinned_reference() {
    use std::{env, fs, process, process::Command};

    let executable = env::var_os("PSEINT_REFERENCE").expect("set PSEINT_REFERENCE");
    let directory = env::temp_dir().join(format!("pseint-reference-cases-{}", process::id()));
    fs::create_dir(&directory).unwrap();
    struct TemporaryDirectory(std::path::PathBuf);
    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = TemporaryDirectory(directory.clone());
    let path = directory.join("case.psc");
    for case in CASES {
        fs::write(&path, case.source()).unwrap();
        let mut command = Command::new(&executable);
        command
            .arg(&path)
            .args(["--nouser", "--noinput", "--rawerrors", "--seed=1"]);
        if let Some(input) = case.input {
            command.arg(format!("--input={input}"));
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}: {:?}", case.id, output.status);
        assert!(output.stderr.is_empty(), "{}: {:?}", case.id, output.stderr);
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            case.reference_stdout(),
            "{}",
            case.id
        );
    }
}
