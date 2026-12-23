//! Mini motor de estadísticas con API C.
//!
//! C solo ve punteros a `DataSet`: no conoce sus campos. Cada función comprueba
//! los punteros nulos y comunica los errores con un valor, nunca con un panic.
//!
//! `FfiError` y `dataset_len` están resueltas y sirven de modelo.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

/// Códigos de error. C los recibe como un `enum`.
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub enum FfiError {
    Ok = 0,
    NullPointer = 1,
    EmptyData = 2,
}

/// Conjunto de datos. Es opaco para C, así que no necesita `#[repr(C)]`.
pub struct DataSet {
    values: Vec<f64>,
    label: String,
}

/// Número de valores; 0 si `ptr` es nulo.
///
/// # Safety
/// `ptr` es nulo o viene de `dataset_new` y no se ha liberado.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_len(ptr: *const DataSet) -> usize {
    // SAFETY: el caller garantiza que, si no es nulo, es válido.
    match unsafe { ptr.as_ref() } {
        Some(dataset) => dataset.values.len(),
        None => 0,
    }
}

/// Crea un `DataSet` vacío. C debe liberarlo con `dataset_free`.
///
/// Devuelve un puntero nulo si `label` es nulo o no es UTF-8 válido.
///
/// # Safety
/// TODO: documenta qué debe garantizar el caller
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_new(label: *const c_char) -> *mut DataSet {
    todo!("Valida label, cópialo a un String y entrega el DataSet con Box::into_raw")
}

/// Libera un `DataSet`. Con un puntero nulo no hace nada.
///
/// # Safety
/// TODO
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_free(ptr: *mut DataSet) {
    todo!()
}

/// Agrega un valor. Devuelve `NullPointer` si `ptr` es nulo.
///
/// # Safety
/// TODO
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_push(ptr: *mut DataSet, value: f64) -> FfiError {
    todo!()
}

/// Escribe la media en `out`.
///
/// Devuelve `NullPointer` si algún puntero es nulo y `EmptyData` si no hay valores.
/// En ambos casos no toca `out`.
///
/// # Safety
/// TODO
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_mean(ptr: *const DataSet, out: *mut f64) -> FfiError {
    todo!()
}

/// Copia de la etiqueta. C debe liberarla con `dataset_string_free`, no con `free`.
///
/// Devuelve un puntero nulo si `ptr` es nulo.
///
/// # Safety
/// TODO
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_label(ptr: *const DataSet) -> *mut c_char {
    todo!()
}

/// Libera una cadena de `dataset_label`. Con un puntero nulo no hace nada.
///
/// # Safety
/// TODO
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dataset_string_free(text: *mut c_char) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    // SAFETY (todos los tests): los punteros son nulos o vienen de datos vivos del test.

    #[test]
    fn full_cycle() {
        let dataset = unsafe { dataset_new(c"ventas".as_ptr()) };
        assert!(!dataset.is_null());
        assert_eq!(unsafe { dataset_len(dataset) }, 0);
        assert_eq!(unsafe { dataset_push(dataset, 10.0) }, FfiError::Ok);
        assert_eq!(unsafe { dataset_push(dataset, 20.0) }, FfiError::Ok);
        assert_eq!(unsafe { dataset_len(dataset) }, 2);

        let mut mean = 0.0;
        assert_eq!(unsafe { dataset_mean(dataset, &mut mean) }, FfiError::Ok);
        assert!((mean - 15.0).abs() < 1e-10);
        unsafe { dataset_free(dataset) };
    }

    #[test]
    fn new_rejects_bad_labels() {
        assert!(unsafe { dataset_new(ptr::null()) }.is_null());
        assert!(unsafe { dataset_new(c"\xFF".as_ptr()) }.is_null());
    }

    #[test]
    fn mean_of_empty_dataset() {
        let dataset = unsafe { dataset_new(c"vacio".as_ptr()) };
        let mut mean = 7.0;
        assert_eq!(
            unsafe { dataset_mean(dataset, &mut mean) },
            FfiError::EmptyData
        );
        assert_eq!(mean, 7.0); // no se toca
        unsafe { dataset_free(dataset) };
    }

    #[test]
    fn label_is_copied() {
        let dataset = unsafe { dataset_new(c"año 2024".as_ptr()) };
        let label = unsafe { dataset_label(dataset) };
        unsafe { dataset_free(dataset) };
        // La copia sobrevive al DataSet
        assert_eq!(unsafe { CStr::from_ptr(label) }, c"año 2024");
        unsafe { dataset_string_free(label) };
    }

    #[test]
    fn null_pointers_are_errors_not_crashes() {
        let mut mean = 0.0;
        assert_eq!(unsafe { dataset_len(ptr::null()) }, 0);
        assert_eq!(
            unsafe { dataset_push(ptr::null_mut(), 1.0) },
            FfiError::NullPointer
        );
        assert_eq!(
            unsafe { dataset_mean(ptr::null(), &mut mean) },
            FfiError::NullPointer
        );
        assert!(unsafe { dataset_label(ptr::null()) }.is_null());
        unsafe { dataset_free(ptr::null_mut()) };
        unsafe { dataset_string_free(ptr::null_mut()) };
    }

    #[test]
    fn mean_rejects_null_out() {
        let dataset = unsafe { dataset_new(c"x".as_ptr()) };
        unsafe { dataset_push(dataset, 1.0) };
        assert_eq!(
            unsafe { dataset_mean(dataset, ptr::null_mut()) },
            FfiError::NullPointer
        );
        unsafe { dataset_free(dataset) };
    }
}
