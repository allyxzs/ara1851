//! Minimal JSON value + parser + string escaping (std only, zero crates).
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(BTreeMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(m) => m.get(key),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> f64 {
        match self {
            Value::Num(x) => *x,
            _ => 0.0,
        }
    }
    pub fn as_str(&self) -> &str {
        match self {
            Value::Str(s) => s,
            _ => "",
        }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self, Value::Bool(true))
    }
    pub fn as_arr(&self) -> &[Value] {
        match self {
            Value::Arr(v) => v,
            _ => &[],
        }
    }
}

pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&self) -> u8 {
        *self.bytes.get(self.pos).unwrap_or(&0)
    }
    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.peek() {
            b'{' => {
                self.pos += 1;
                let mut map = BTreeMap::new();
                self.ws();
                if self.peek() == b'}' {
                    self.pos += 1;
                    return Ok(Value::Obj(map));
                }
                loop {
                    let key = match self.value()? {
                        Value::Str(s) => s,
                        _ => return Err("object key must be string".into()),
                    };
                    self.ws();
                    if self.peek() != b':' {
                        return Err("expected :".into());
                    }
                    self.pos += 1;
                    let val = self.value()?;
                    map.insert(key, val);
                    self.ws();
                    match self.peek() {
                        b',' => {
                            self.pos += 1;
                        }
                        b'}' => {
                            self.pos += 1;
                            return Ok(Value::Obj(map));
                        }
                        _ => return Err("expected , or }".into()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut arr = Vec::new();
                self.ws();
                if self.peek() == b']' {
                    self.pos += 1;
                    return Ok(Value::Arr(arr));
                }
                loop {
                    arr.push(self.value()?);
                    self.ws();
                    match self.peek() {
                        b',' => {
                            self.pos += 1;
                        }
                        b']' => {
                            self.pos += 1;
                            return Ok(Value::Arr(arr));
                        }
                        _ => return Err("expected , or ]".into()),
                    }
                }
            }
            b'"' => {
                self.pos += 1;
                let mut s = String::new();
                loop {
                    match self.peek() {
                        0 => return Err("unterminated string".into()),
                        b'"' => {
                            self.pos += 1;
                            return Ok(Value::Str(s));
                        }
                        b'\\' => {
                            self.pos += 1;
                            match self.peek() {
                                b'n' => s.push('\n'),
                                b't' => s.push('\t'),
                                b'r' => s.push('\r'),
                                b'u' => {
                                    let hex = std::str::from_utf8(
                                        &self.bytes[self.pos + 1..self.pos + 5],
                                    )
                                    .map_err(|_| "bad \\u")?;
                                    let code =
                                        u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                                    s.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                                    self.pos += 4;
                                }
                                c => s.push(c as char),
                            }
                            self.pos += 1;
                        }
                        _ => {
                            // Copy one UTF-8 char.
                            let rest = std::str::from_utf8(&self.bytes[self.pos..])
                                .map_err(|_| "bad utf-8")?;
                            let c = rest.chars().next().unwrap();
                            s.push(c);
                            self.pos += c.len_utf8();
                        }
                    }
                }
            }
            b't' => {
                self.lit("true")?;
                Ok(Value::Bool(true))
            }
            b'f' => {
                self.lit("false")?;
                Ok(Value::Bool(false))
            }
            b'n' => {
                self.lit("null")?;
                Ok(Value::Null)
            }
            _ => {
                let start = self.pos;
                while self.pos < self.bytes.len()
                    && matches!(
                        self.bytes[self.pos],
                        b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E'
                    )
                {
                    self.pos += 1;
                }
                let text =
                    std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "bad number")?;
                text.parse::<f64>()
                    .map(Value::Num)
                    .map_err(|_| format!("bad number {text}"))
            }
        }
    }
    fn lit(&mut self, word: &str) -> Result<(), String> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(())
        } else {
            Err(format!("expected {word}"))
        }
    }
}

pub fn parse(text: &str) -> Result<Value, String> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
    };
    let v = p.value()?;
    p.ws();
    if p.pos != p.bytes.len() {
        return Err("trailing characters".into());
    }
    Ok(v)
}
