use potoo_pseint_interpreter::{EditorConstruct, editor_line};

#[test]
fn projects_native_line_information_and_recovered_fragments() {
    let source = "Algoritmo Demo\n    Definir x Como Entero\n    Leer x\nFinAlgoritmo";
    let declaration = editor_line(source, 2).unwrap();
    assert_eq!((declaration.line, declaration.column), (2, 5));
    assert_eq!(declaration.construct, EditorConstruct::VariableDeclaration);
    assert_eq!(declaration.variables[0].name, "x");
    assert!(!declaration.recovered);
    let input = editor_line(source, 3).unwrap();
    assert_eq!(input.construct, EditorConstruct::Input);
    let call = input.call.unwrap();
    assert_eq!(call.member, "leer");
    assert!(call.arguments.is_empty());
    let incomplete = "Algoritmo Demo\n    Definir x Como Entero\n    Definir roto Como";
    assert!(editor_line(incomplete, 2).unwrap().recovered);
    assert!(editor_line(incomplete, 3).is_none());
}
