use potoo_pseint_interpreter::check;

#[test]
fn resolves_forward_and_backward_routines_without_confusing_variables() {
    let source = "SubProceso Primero()\nSegundo()\nFinSubProceso\n\
                  Algoritmo Demo\nPrimero()\nFinAlgoritmo\n\
                  SubProceso Segundo()\nFinSubProceso\n";
    check(source).unwrap();
    assert!(
        check(&source.replace("Primero()\nFinAlgoritmo", "Segundo <- 1\nFinAlgoritmo")).is_err()
    );
    assert!(check(&source.replace("SubProceso Segundo()", "SubProceso PRIMERO()")).is_err());
}
