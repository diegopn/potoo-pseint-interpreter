use std::io::Cursor;

use potoo_pseint_interpreter::{Host, run_with_host};

struct Seed(u32);

impl Host for Seed {
    fn random_seed(&mut self) -> u32 {
        self.0
    }
}

// PSeInt 20220506, default profile, Linux x86_64, seeds 1 and 7.
#[test]
fn seeded_programs_include_draws_from_syntax_checking() {
    let cases = [
        (
            "Algoritmo Sorteo\nEscribir Azar(100)\nFinAlgoritmo",
            ["86\n", "99\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             a <- Azar(100)+Azar(100)\n\
             Escribir a, \":\", Azar(100)\nFinAlgoritmo",
            ["108:35\n", "96:43\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Si Falso Y Azar(100)>0 Entonces\n\
             Escribir Azar(100)\nSino\nEscribir Azar(100)\nFinSi\n\
             Escribir Azar(100)\nFinAlgoritmo",
            ["93\n35\n", "25\n43\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Escribir Azar(Azar(100)+1), \":\", Azar(100)\nFinAlgoritmo",
            ["1:35\n", "29:43\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Definir x Como Entero\nx <- 100\n\
             Escribir Azar(x), \":\", Azar(100)\nFinAlgoritmo",
            ["86:77\n", "99:99\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Segun Azar(100) Hacer\nAzar(100): Escribir Azar(100)\n\
             De Otro Modo: Escribir 0\nFinSegun\n\
             Escribir Azar(100)\nFinAlgoritmo",
            ["0\n92\n", "0\n97\n"],
        ),
        (
            "Algoritmo Sorteo\nEscribir Azar(100)\nFinAlgoritmo\n\
             Funcion r <- F(x)\nr <- x+Azar(100)\nFinFuncion",
            ["77\n", "99\n"],
        ),
        (
            "Funcion r <- F(x)\nr <- x+Azar(100)\nFinFuncion\n\
             Algoritmo Sorteo\nEscribir F(Azar(100)), \":\", Azar(100)\nFinAlgoritmo",
            ["108:35\n", "96:43\n"],
        ),
        (
            "SubProceso Pasa(x)\nEscribir x, \":\", Azar(100)\nFinSubProceso\n\
             Algoritmo Sorteo\nDimension a(100)\nPasa(a(Azar(100)+1))\n\
             Escribir Azar(100)\nFinAlgoritmo",
            [":15\n93\n", ":71\n25\n"],
        ),
        (
            "SubProceso Pasa(x)\nEscribir x, \":\", Azar(100)\nFinSubProceso\n\
             Algoritmo Sorteo\nDimension a(100)\nPasa((a(Azar(100)+1)))\n\
             Escribir Azar(100)\nFinAlgoritmo",
            [":93\n35\n", ":25\n43\n"],
        ),
        (
            "Algoritmo Sorteo\nSi Falso Entonces\n\
             Escribir Azar(0), Azar(100)\nFinSi\n\
             Escribir Azar(Abs(-100)), \":\", Azar(100)\nFinAlgoritmo",
            ["15:93\n", "71:25\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Escribir Azar(ConvertirANumero(\"100\")), \":\", Azar(100)\nFinAlgoritmo",
            ["77:15\n", "99:71\n"],
        ),
        (
            "Algoritmo Sorteo\nEscribir Azar(100) Es Entero\n\
             Escribir Azar(100)\nFinAlgoritmo",
            ["FALSO\n35\n", "FALSO\n43\n"],
        ),
        (
            "Algoritmo Sorteo\n\
             Para i <- Azar(100) Hasta 0 Con Paso 1 Hacer\n\
             Escribir Azar(100)\nFinPara\nEscribir Azar(100)\nFinAlgoritmo",
            ["93\n", "25\n"],
        ),
    ];
    for (source, expected) in cases {
        for (seed, expected) in [1, 7].into_iter().zip(expected) {
            let mut output = Vec::new();
            run_with_host(source, &mut Cursor::new(""), &mut output, &mut Seed(seed)).unwrap();
            assert_eq!(
                String::from_utf8(output).unwrap(),
                expected,
                "{source}, seed {seed}"
            );
        }
    }
}
