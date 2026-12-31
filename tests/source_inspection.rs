use potoo_pseint_interpreter::{SourceConstruct, declared_names, source_info};

#[test]
fn inspects_nested_statements_and_original_names() {
    let source = "Algoritmo Demo\n  Definir Nota, Suma Como Real\n  Dimension datos[3, 4]\n  Mientras Nota > 0 Hacer\n    Suma <- Suma + Nota\n  FinMientras\nFinAlgoritmo\nFuncion resultado <- Factorial(numero Por Referencia)\n  resultado <- numero\nFinFuncion\n";
    let declaration = source_info(source, 2).unwrap();
    assert_eq!(declaration.construct, SourceConstruct::VariableDeclaration);
    assert_eq!(declaration.variables[0].name, "Nota");
    assert_eq!(declaration.variables[0].type_name.as_deref(), Some("Real"));
    assert_eq!(
        source_info(source, 3).unwrap().variables[0].dimensions,
        [Some(3), Some(4)]
    );
    assert_eq!(
        source_info(source, 4).unwrap().construct,
        SourceConstruct::Loop
    );
    assert_eq!(
        source_info(source, 5).unwrap().name.as_deref(),
        Some("Suma")
    );
    let routine = source_info(source, 8).unwrap();
    assert_eq!(routine.construct, SourceConstruct::Function);
    assert_eq!(routine.name.as_deref(), Some("Factorial"));
    assert_eq!(routine.result_name.as_deref(), Some("resultado"));
    assert!(routine.parameters[0].by_reference);
}

#[test]
fn incomplete_sources_use_parser_validated_fragments() {
    let source = "Definir nota, suma Como Real\nDimension datos[3]\n// Definir oculto Como Entero\nFuncion resultado <- sumar(valor)\n";
    assert_eq!(
        declared_names(source),
        ["nota", "suma", "datos", "resultado", "sumar", "valor"]
    );
    let routine = source_info(source, 4).unwrap();
    assert_eq!(routine.construct, SourceConstruct::Function);
    assert_eq!(routine.name.as_deref(), Some("sumar"));
    assert_eq!(routine.parameters[0].name, "valor");
    assert_eq!(
        source_info("Mientras x > 0 Hacer", 1).unwrap().construct,
        SourceConstruct::Loop
    );
    assert!(source_info("Definir x Como", 1).is_none());
}

#[test]
fn incomplete_large_sources_only_recover_declarations() {
    let mut source = String::from("Algoritmo Demo\n    Definir Contador Como Entero\n");
    source.push_str(&"  Escribir \"texto\" // Definir oculto Como Real\n".repeat(6_000));
    source.push_str("    Dimension datos[3]\n    Definir roto Como\n");
    assert_eq!(declared_names(&source), ["Contador", "datos"]);
    let item = source_info(&source, 2).unwrap();
    assert!(item.recovered);
    assert_eq!(item.column, 5);
    assert_eq!(item.variables[0].name, "Contador");
}

#[test]
fn preserves_original_unicode_names_on_a_long_declaration() {
    let names = (0..500)
        .map(|index| format!("Valor{index}"))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!("Algoritmo Demo\nDefinir Árbol, {names}, Ñandú Como Real\nFinAlgoritmo");
    let info = source_info(&source, 2).unwrap();
    assert_eq!(info.variables[0].name, "Árbol");
    assert_eq!(info.variables[501].name, "Ñandú");
}
