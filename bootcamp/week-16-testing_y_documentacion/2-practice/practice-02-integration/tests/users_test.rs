//! Tests de integracion para el almacen de usuarios

use practice_02_integration::UserStore;

mod common;

// Ejemplo resuelto: solo usa la API publica de la biblioteca
#[test]
fn test_user_not_found() {
    let store = UserStore::new();
    assert!(store.find(999).is_none());
}

#[test]
fn test_full_flow_add_find() {
    todo!("Agrega dos usuarios y buscalos por el ID que devolvio add")
}

#[test]
fn test_find_by_name() {
    let store = common::create_test_store();
    todo!("Busca \"garcia\" en minusculas: debe haber un resultado, Ana Garcia. Total: {}", store.total())
}

#[test]
fn test_remove_user() {
    let mut store = common::create_test_store();
    let removed = store.remove(1);
    todo!("Comprueba removed, el nuevo total y que find(1) no encuentre nada: {removed:?}")
}

#[test]
fn test_list_active() {
    let store = common::create_test_store();
    todo!("Los usuarios nuevos nacen activos: {:?}", store.list_active())
}
