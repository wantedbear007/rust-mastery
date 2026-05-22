//! # Operations Module
//!
//! Sub-module of `math` providing division and modulo.

/// Divides two numbers. Returns Ok(result) or Err if divisor is zero.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

/// Computes a modulo b. Returns Err if b is zero.
pub fn modulo(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("modulo by zero"))
    } else {
        Ok(a % b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_divide() {
        assert_eq!(divide(10, 2), Ok(5));
        assert!(divide(10, 0).is_err());
    }

    #[test]
    fn test_modulo() {
        assert_eq!(modulo(10, 3), Ok(1));
        assert!(modulo(10, 0).is_err());
    }
}
