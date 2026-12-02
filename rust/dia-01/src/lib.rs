pub fn saludo(nombre: &str) -> String {
    format!("¡Hola, {nombre}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saluda_por_nombre() {
        assert_eq!(saludo("Ana"), "¡Hola, Ana!");
    }
}
