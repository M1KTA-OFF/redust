use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum Command {
    Get(String),
    Set(String, String),
    Del(String),
    Incr(String),
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    InvalidOperation(String),
    InvalidArgumentCount { required: usize, received: usize },
}

use std::fmt;
impl Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "Empty"),
            ParseError::InvalidOperation(cmd) => write!(f, "Invalid operation: {cmd}"),
            ParseError::InvalidArgumentCount { required, received } => write!(
                f,
                "Invalid argument count, expected: {required}, got: {received}"
            ),
        }
    }
}

fn arg_check(rec: usize, req: usize) -> Result<(), ParseError> {
    if rec != req {
        return Err(ParseError::InvalidArgumentCount {
            received: rec,
            required: req,
        });
    }
    Ok(())
}

pub fn parse(line: &str) -> Result<Command, ParseError> {
    let parsed: Vec<&str> = line.split_whitespace().collect();
    let cmd = parsed.first().ok_or(ParseError::Empty)?;
    let received = parsed.len() - 1;

    match cmd.to_uppercase().as_str() {
        "SET" => {
            arg_check(received, 2)?;
            let var = parsed[1];
            let value = parsed[2];
            Ok(Command::Set(var.to_string(), value.to_string()))
        }
        "GET" => {
            arg_check(received, 1)?;
            let key = parsed[1];
            Ok(Command::Get(key.to_string()))
        }
        "DEL" => {
            arg_check(received, 1)?;
            let key = parsed[1];
            Ok(Command::Del(key.to_string()))
        }
        "INCR" => {
            arg_check(received, 1)?;
            let key = parsed[1];
            Ok(Command::Incr(key.to_string()))
        }
        _ => Err(ParseError::InvalidOperation(cmd.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_set() {
        assert_eq!(
            parse("SET name Ivan"),
            Ok(Command::Set("name".to_string(), "Ivan".to_string()))
        )
    }
    #[test]
    fn basic_get() {
        assert_eq!(parse("get name"), Ok(Command::Get("name".to_string())))
    }
    #[test]
    fn empty_parse() {
        assert_eq!(parse(""), Err(ParseError::Empty))
    }
    #[test]
    fn invalid_operation() {
        assert_eq!(
            parse("FLY away"),
            Err(ParseError::InvalidOperation("FLY".to_string()))
        )
    }
    #[test]
    fn invalid_arg_count() {
        assert_eq!(
            parse("SET name"),
            Err(ParseError::InvalidArgumentCount {
                required: 2,
                received: 1
            })
        )
    }
    #[test]
    fn incr_test() {
        assert_eq!(parse("INCR test"), Ok(Command::Incr("test".to_string())))
    }
}
