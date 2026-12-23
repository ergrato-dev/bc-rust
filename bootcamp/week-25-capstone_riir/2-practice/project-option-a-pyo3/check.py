"""Comprueba el módulo desde Python:  maturin develop --uv && python check.py"""

import capstone_option_a as calc


def error_of(source, kind):
    """Devuelve el mensaje de la excepción, que debe ser de tipo kind."""
    try:
        calc.evaluate(source)
    except kind as error:
        return str(error)
    raise AssertionError(f"{source!r} no lanzó {kind.__name__}")


assert calc.tokenize("3 + 4") == ["3", "+", "4"]
assert calc.evaluate("2 * -(1 + 2)") == -6.0

assert "ñ" in error_of("1 + ñ", ValueError)
assert error_of("(2 + 3", ValueError)
assert error_of("1 / 0", ZeroDivisionError)
# Sin límite de anidamiento, esta línea cerraría Python sin ninguna excepción
assert error_of("(" * 100_000, ValueError)

assert calc.evaluate.__doc__, "falta la documentación de evaluate"
print("Correcto")
