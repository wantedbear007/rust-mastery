#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Ping,
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Exists { key: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Response {
    Simple(String),
    Bulk(Option<String>),
    Integer(i64),
    Error(String),
}

impl Response {
    pub fn encode(&self) -> String {
        match self {
            Response::Simple(s) => format!("+{}\r\n", s),
            Response::Bulk(Some(s)) => format!("${}\r\n{}\r\n", s.len(), s),
            Response::Bulk(None) => "$-1\r\n".to_string(),
            Response::Integer(n) => format!(":{}\r\n", n),
            Response::Error(e) => format!("-{}\r\n", e),
        }
    }
}

pub fn parse_command(line: &str) -> Result<Command, String> {
    let line = line.trim();
    if line.is_empty() {
        return Err("Empty command".to_string());
    }
    let parts: Vec<&str> = line.splitn(3, ' ').collect();
    match parts[0].to_uppercase().as_str() {
        "PING" => Ok(Command::Ping),
        "SET" if parts.len() >= 3 => Ok(Command::Set {
            key: parts[1].to_string(),
            value: parts[2].to_string(),
        }),
        "GET" if parts.len() >= 2 => Ok(Command::Get {
            key: parts[1].to_string(),
        }),
        "DEL" if parts.len() >= 2 => Ok(Command::Del {
            key: parts[1].to_string(),
        }),
        "EXISTS" if parts.len() >= 2 => Ok(Command::Exists {
            key: parts[1].to_string(),
        }),
        "SET" => Err("SET requires key and value".to_string()),
        "GET" | "DEL" | "EXISTS" => Err(format!("{} requires a key", parts[0])),
        _ => Err(format!("Unknown command: {}", parts[0])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ping() {
        assert_eq!(parse_command("PING"), Ok(Command::Ping));
    }

    #[test]
    fn test_parse_set() {
        assert_eq!(
            parse_command("SET foo bar"),
            Ok(Command::Set {
                key: "foo".to_string(),
                value: "bar".to_string()
            })
        );
    }

    #[test]
    fn test_parse_get() {
        assert_eq!(
            parse_command("GET foo"),
            Ok(Command::Get {
                key: "foo".to_string()
            })
        );
    }

    #[test]
    fn test_parse_del() {
        assert_eq!(
            parse_command("DEL foo"),
            Ok(Command::Del {
                key: "foo".to_string()
            })
        );
    }

    #[test]
    fn test_parse_exists() {
        assert_eq!(
            parse_command("EXISTS foo"),
            Ok(Command::Exists {
                key: "foo".to_string()
            })
        );
    }

    #[test]
    fn test_parse_unknown() {
        assert!(parse_command("FOOBAR").is_err());
    }

    #[test]
    fn test_response_encode_simple() {
        assert_eq!(Response::Simple("OK".to_string()).encode(), "+OK\r\n");
    }

    #[test]
    fn test_response_encode_bulk() {
        assert_eq!(
            Response::Bulk(Some("hello".to_string())).encode(),
            "$5\r\nhello\r\n"
        );
    }

    #[test]
    fn test_response_encode_null_bulk() {
        assert_eq!(Response::Bulk(None).encode(), "$-1\r\n");
    }

    #[test]
    fn test_response_encode_integer() {
        assert_eq!(Response::Integer(1).encode(), ":1\r\n");
    }
}
