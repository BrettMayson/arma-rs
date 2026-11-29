use crate::value::{IntoArma, Value};

/// Convert a type to a successful or failed extension result
pub trait IntoExtResult {
    /// Convert a type to a successful or failed extension result
    fn to_ext_result(&self) -> Result<Value, Value>;
}

impl<T> IntoExtResult for T
where
    T: IntoArma,
{
    fn to_ext_result(&self) -> Result<Value, Value> {
        Ok(self.to_arma())
    }
}

impl<T, E> IntoExtResult for Result<T, E>
where
    T: IntoArma,
    E: IntoArma,
{
    fn to_ext_result(&self) -> Result<Value, Value> {
        match self {
            Ok(v) => Ok(v.to_arma()),
            Err(e) => Err(e.to_arma()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value() {
        assert_eq!(
            Ok(Value::Boolean(true)),
            Value::Boolean(true).to_ext_result()
        );
    }

    #[test]
    fn option_none() {
        assert_eq!(Ok(Value::Null), None::<&str>.to_ext_result());
    }

    #[test]
    fn option_some() {
        assert_eq!(
            Ok(Value::String("Hello".into())),
            Some("Hello".to_string()).to_ext_result()
        );
    }

    #[test]
    fn result_ok() {
        assert_eq!(
            Ok(Value::Number(42.0)),
            Ok::<Value, Value>(Value::Number(42.0)).to_ext_result()
        );
    }

    #[test]
    fn result_err() {
        assert_eq!(
            Err(Value::String("Hello".into())),
            Err::<Value, Value>(Value::String("Hello".into())).to_ext_result()
        );
    }

    #[test]
    fn result_unit_ok() {
        assert_eq!(Ok(Value::Null), Ok::<(), String>(()).to_ext_result());
    }

    #[test]
    fn result_unit_err() {
        assert_eq!(Err(Value::Null), Err::<String, ()>(()).to_ext_result());
    }

    #[test]
    fn result_value_mixed() {
        assert_eq!(
            Ok(Value::Number(1.0)),
            Ok::<Value, String>(Value::Number(1.0)).to_ext_result()
        );
        assert_eq!(
            Err(Value::String("bad".into())),
            Err::<i32, Value>(Value::String("bad".into())).to_ext_result()
        );
    }

    #[test]
    fn result_unit_both() {
        assert_eq!(Ok(Value::Null), Ok::<(), ()>(()).to_ext_result());
    }
}
