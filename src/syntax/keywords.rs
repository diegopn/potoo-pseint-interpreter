// The parser, lexer and editor catalog share these spellings.
macro_rules! keywords {
    ($($word:ident => $label:literal),+ $(,)?) => {
        $(pub(crate) const $word: &str = stringify!($word);)+
        pub(crate) fn is_keyword(word: &str) -> bool {
            matches!(word, $(stringify!($word))|+)
        }
        /// Keywords recognized by this profile, with their display spellings.
        pub const LANGUAGE_KEYWORDS: &[&str] = &[$($label),+];
        #[cfg(test)]
        const SPELLINGS: &[(&str, &str)] = &[$(($word, $label)),+];
    };
}

keywords! {
    ALGORITMO => "Algoritmo",
    FINALGORITMO => "FinAlgoritmo",
    PROCESO => "Proceso",
    FINPROCESO => "FinProceso",
    DEFINIR => "Definir",
    COMO => "Como",
    ENTERO => "Entero",
    ENTEROS => "Enteros",
    ENTERA => "Entera",
    ENTERAS => "Enteras",
    REAL => "Real",
    REALES => "Reales",
    LOGICO => "Logico",
    LÓGICO => "Lógico",
    LOGICOS => "Logicos",
    LÓGICOS => "Lógicos",
    LOGICA => "Logica",
    LÓGICA => "Lógica",
    LOGICAS => "Logicas",
    LÓGICAS => "Lógicas",
    CARACTER => "Caracter",
    CARÁCTER => "Carácter",
    CARACTERES => "Caracteres",
    CADENA => "Cadena",
    CADENAS => "Cadenas",
    TEXTO => "Texto",
    TEXTOS => "Textos",
    NUMERO => "Numero",
    NÚMERO => "Número",
    NUMEROS => "Numeros",
    NÚMEROS => "Números",
    NUMERICO => "Numerico",
    NUMÉRICO => "Numérico",
    NUMERICOS => "Numericos",
    NUMÉRICOS => "Numéricos",
    NUMERICA => "Numerica",
    NUMÉRICA => "Numérica",
    NUMERICAS => "Numericas",
    NUMÉRICAS => "Numéricas",
    ESCRIBIR => "Escribir",
    IMPRIMIR => "Imprimir",
    MOSTRAR => "Mostrar",
    INFORMAR => "Informar",
    LEER => "Leer",
    SIN => "Sin",
    SALTAR => "Saltar",
    BAJAR => "Bajar",
    SINSALTAR => "SinSaltar",
    SINBAJAR => "SinBajar",
    SI => "Si",
    ENTONCES => "Entonces",
    SINO => "Sino",
    FINSI => "FinSi",
    MIENTRAS => "Mientras",
    HACER => "Hacer",
    FINMIENTRAS => "FinMientras",
    PARA => "Para",
    CADA => "Cada",
    PARACADA => "ParaCada",
    DESDE => "Desde",
    DE => "De",
    EN => "En",
    HASTA => "Hasta",
    CON => "Con",
    PASO => "Paso",
    FINPARA => "FinPara",
    REPETIR => "Repetir",
    QUE => "Que",
    SEGUN => "Segun",
    SEGÚN => "Según",
    FINSEGUN => "FinSegun",
    FINSEGÚN => "FinSegún",
    CASO => "Caso",
    SIES => "SiEs",
    OPCION => "Opcion",
    OPCIÓN => "Opción",
    OTRO => "Otro",
    MODO => "Modo",
    DIMENSION => "Dimension",
    DIMENSIÓN => "Dimensión",
    FUNCION => "Funcion",
    FUNCIÓN => "Función",
    FINFUNCION => "FinFuncion",
    FINFUNCIÓN => "FinFunción",
    SUBPROCESO => "SubProceso",
    FINSUBPROCESO => "FinSubProceso",
    SUBALGORITMO => "SubAlgoritmo",
    FINSUBALGORITMO => "FinSubAlgoritmo",
    POR => "Por",
    VALOR => "Valor",
    COPIA => "Copia",
    REFERENCIA => "Referencia",
    VERDADERO => "Verdadero",
    FALSO => "Falso",
    ESPERAR => "Esperar",
    ESPERARTECLA => "EsperarTecla",
    UNA => "Una",
    TECLA => "Tecla",
    SEGUNDO => "Segundo",
    SEGUNDOS => "Segundos",
    MILISEGUNDO => "Milisegundo",
    MILISEGUNDOS => "Milisegundos",
    LIMPIAR => "Limpiar",
    BORRAR => "Borrar",
    PANTALLA => "Pantalla",
    LIMPIARPANTALLA => "LimpiarPantalla",
    BORRARPANTALLA => "BorrarPantalla",
    ES => "Es",
    SON => "Son",
    PAR => "Par",
    IMPAR => "Impar",
    POSITIVO => "Positivo",
    POSITIVA => "Positiva",
    NEGATIVO => "Negativo",
    NEGATIVA => "Negativa",
    CERO => "Cero",
    DIVISIBLE => "Divisible",
    MULTIPLO => "Multiplo",
    DISTINTO => "Distinto",
    DISTINTA => "Distinta",
    A => "A",
    IGUAL => "Igual",
    MAYOR => "Mayor",
    MENOR => "Menor",
    FIN => "Fin",
    Y => "Y",
    O => "O",
    NO => "No",
    MOD => "Mod",
}

#[cfg(test)]
mod tests {
    use super::{LANGUAGE_KEYWORDS, SPELLINGS};

    #[test]
    fn labels_are_unique_without_case() {
        let names = LANGUAGE_KEYWORDS
            .iter()
            .map(|name| name.to_uppercase())
            .collect::<std::collections::HashSet<_>>();
        assert_eq!(names.len(), LANGUAGE_KEYWORDS.len());
        for (spelling, label) in SPELLINGS {
            assert_eq!(*spelling, label.to_uppercase());
        }
    }
}
