use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum Command {
    Get(String),
    Set(String, String),
    Del(String),
    Incr(String),
    Expire(String, u64),
    Ttl(String),
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    InvalidOperation(String),
    InvalidArgumentCount { required: usize, received: usize },
    InvalidNumberLiteral(String),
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
            ParseError::InvalidNumberLiteral(lit) => {
                write!(f, "Invalid number literal: {lit}")
            }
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

fn arg_check_not_less(rec: usize, req: usize) -> Result<(), ParseError> {
    if rec < req {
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
            arg_check_not_less(received, 2)?;
            let (_, tmp) = line
                .trim_start()
                .split_once(char::is_whitespace)
                .ok_or(ParseError::Empty)?;
            let (var, val) = tmp
                .trim_start()
                .split_once(char::is_whitespace)
                .ok_or(ParseError::Empty)?;
            Ok(Command::Set(var.trim_end().to_string(), val.to_string()))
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
        "EXPIRE" => {
            arg_check(received, 2)?;
            let key = parsed[1];
            let ttl = parsed[2]
                .parse::<u64>()
                .map_err(|_| ParseError::InvalidNumberLiteral(parsed[2].to_string()))?;
            Ok(Command::Expire(key.to_string(), ttl))
        }
        "TTL" => {
            arg_check(received, 1)?;
            let key = parsed[1];
            Ok(Command::Ttl(key.to_string()))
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
            parse("SET name Ivan Petrov"),
            Ok(Command::Set("name".to_string(), "Ivan Petrov".to_string()))
        )
    }
    #[test]
    fn set_hard_cases() {
        assert_eq!(
            parse(" SET name Ivan"),
            Ok(Command::Set("name".to_string(), "Ivan".to_string()))
        );
        assert_eq!(
            parse("SET  name Ivan"),
            Ok(Command::Set("name".to_string(), "Ivan".to_string()))
        );
        assert_eq!(
            parse("SET name "),
            Err(ParseError::InvalidArgumentCount {
                required: 2,
                received: 1
            })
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
    #[test]
    fn expire() {
        assert_eq!(
            parse("EXPIRE test 123"),
            Ok(Command::Expire("test".to_string(), 123))
        );
        assert_eq!(
            parse("EXPIRE test wr"),
            Err(ParseError::InvalidNumberLiteral("wr".to_string()))
        )
    }
    #[test]
    fn ttl() {
        assert_eq!(parse("TTL test"), Ok(Command::Ttl("test".to_string())))
    }
}
