//! Práctica 01: Box y Tipos Recursivos
//!
//! En esta práctica aprenderás a:
//! - Usar Box para almacenar datos en el heap
//! - Implementar tipos recursivos (lista enlazada)
//! - Trabajar con árboles binarios

fn main() {
    println!("=== Práctica 01: Box y Tipos Recursivos ===\n");

    // Ejercicio 1: Lista enlazada básica
    println!("--- Ejercicio 1: Lista Enlazada ---");
    let list = List::new()
        .prepend(3)
        .prepend(2)
        .prepend(1);
    println!("Lista: {:?}", list);
    println!("Longitud: {}", list.len());
    println!("Suma: {}", list.sum());

    // Ejercicio 2: Árbol binario
    println!("\n--- Ejercicio 2: Árbol Binario ---");
    let tree = create_example_tree();
    println!("Árbol: {:?}", tree);
    println!("Profundidad: {}", tree.depth());
    println!("Suma: {}", tree.sum());

    // Ejercicio 3: Expresiones matemáticas
    println!("\n--- Ejercicio 3: Expresiones ---");
    // (2 + 3) * 4 = 20
    let expr = create_example_expr();
    println!("Resultado: {}", expr.eval());

    println!("\n✅ Todos los ejercicios completados!");
}

// ============================================================
// EJERCICIO 1: Lista Enlazada
// ============================================================

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn new() -> Self {
        todo!("Lista vacía")
    }

    fn prepend(self, value: i32) -> Self {
        todo!("El nodo nuevo guarda la lista anterior en un Box")
    }

    fn len(&self) -> usize {
        todo!("match con recursión sobre la cola")
    }

    fn sum(&self) -> i32 {
        todo!("Igual que len, sumando valores")
    }
}

// ============================================================
// EJERCICIO 2: Árbol Binario
// ============================================================

#[derive(Debug)]
struct TreeNode {
    value: i32,
    left: Option<Box<TreeNode>>,
    right: Option<Box<TreeNode>>,
}

impl TreeNode {
    fn new(value: i32) -> Self {
        todo!("Nodo hoja, sin hijos")
    }

    fn with_children(value: i32, left: Option<TreeNode>, right: Option<TreeNode>) -> Self {
        todo!("Option::map convierte Option<TreeNode> en Option<Box<TreeNode>>")
    }

    fn depth(&self) -> usize {
        todo!("1 más la mayor profundidad de los hijos")
    }

    fn sum(&self) -> i32 {
        todo!("Valor propio más la suma de los hijos")
    }
}

fn create_example_tree() -> TreeNode {
    //       5
    //      / \
    //     3   8
    //    /
    //   1
    TreeNode::with_children(
        5,
        Some(TreeNode::with_children(
            3,
            Some(TreeNode::new(1)),
            None,
        )),
        Some(TreeNode::new(8)),
    )
}

// ============================================================
// EJERCICIO 3: Expresiones Matemáticas
// ============================================================

#[derive(Debug)]
enum Expr {
    Num(i32),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

impl Expr {
    fn eval(&self) -> i32 {
        todo!("match recursivo: Num, Add y Mul")
    }
}

fn create_example_expr() -> Expr {
    // (2 + 3) * 4
    Expr::Mul(
        Box::new(Expr::Add(
            Box::new(Expr::Num(2)),
            Box::new(Expr::Num(3)),
        )),
        Box::new(Expr::Num(4)),
    )
}

// ============================================================
// TESTS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_empty() {
        let list = List::new();
        assert_eq!(list.len(), 0);
        assert_eq!(list.sum(), 0);
    }

    #[test]
    fn test_list_prepend() {
        let list = List::new().prepend(3).prepend(2).prepend(1);
        assert_eq!(list.len(), 3);
        assert_eq!(list.sum(), 6);
    }

    #[test]
    fn test_tree_leaf() {
        let node = TreeNode::new(5);
        assert_eq!(node.depth(), 1);
        assert_eq!(node.sum(), 5);
    }

    #[test]
    fn test_tree_with_children() {
        let tree = create_example_tree();
        assert_eq!(tree.depth(), 3);
        assert_eq!(tree.sum(), 17);
    }

    #[test]
    fn test_expr_eval() {
        let expr = create_example_expr();
        assert_eq!(expr.eval(), 20);
    }
}
