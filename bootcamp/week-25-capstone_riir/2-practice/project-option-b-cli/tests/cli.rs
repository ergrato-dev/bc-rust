//! Ejecuta el programa como lo haría una persona desde la terminal.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn rwc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rwc"))
}

/// Crea un archivo temporal. Cada test usa nombres distintos.
fn file(name: &str, content: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// Filas de la salida, cada una con sus columnas.
fn rows(output: &Output) -> Vec<Vec<String>> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.split_whitespace().map(String::from).collect())
        .collect()
}

#[test]
fn reads_stdin_without_files() {
    let mut child = rwc()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"hola mundo\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(rows(&output), [["1", "2", "11"]]);
}

#[test]
fn flags_choose_columns_in_fixed_order() {
    let path = file("flags.txt", "uno dos\ntres\n");
    let name = path.to_str().unwrap();
    let output = rwc().arg("-l").arg(&path).output().unwrap();
    assert_eq!(rows(&output), [["2", name]]);
    // El orden de las opciones no cambia el de las columnas
    let output = rwc().args(["-c", "-w"]).arg(&path).output().unwrap();
    assert_eq!(rows(&output), [["3", "13", name]]);
}

#[test]
fn several_files_show_a_total() {
    let (a, b) = (file("total-a.txt", "a\n"), file("total-b.txt", "b c\n"));
    let output = rwc().args([&a, &b]).output().unwrap();
    assert_eq!(rows(&output)[2], ["2", "3", "6", "total"]);
}

#[test]
fn missing_file_fails_but_the_rest_is_counted() {
    let path = file("exists.txt", "a\n");
    let output = rwc().arg("no-existe.txt").arg(&path).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(rows(&output)[0][..3], ["1", "1", "2"]);
    // El error va a stderr, para no mezclarse con los datos
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-existe.txt"));
}
