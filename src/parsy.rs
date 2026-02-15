use std::collections::HashMap;
use std::fs;
use crate::core::json_value::JsonValue;

pub struct Parsy{
    pub data:  String,
    pub pos: usize,
}



impl Parsy {

    pub fn from_str<S:Into<String>> (data: S) -> Result<Self, String> {
        let data = data.into();
        if data.is_empty() {
            return Err("Empty input".into());
        }

        Ok(Parsy{
           data,
            pos: 0,
        })
    }

    pub fn from_file<S:AsRef<str>> (path: S) -> Result<Self, String> {
        let data = fs::read_to_string(path.as_ref())
            .map_err(|_| format!("Cannot read file: {}", path.as_ref()))?;

        Self::from_str(data)
    }





    pub fn parse(&mut self) ->Result<JsonValue, String>{
        let value = self.parse_value()?;
        self.skip_whitespace();

        if self.pos != self.data.len() {
            return Err("Unexpected trailing characters".into());
        }

        Ok(value)

    }
    fn parse_value(&mut self) -> Result<JsonValue, String>{
        self.skip_whitespace();

        let c = self.peek().ok_or("Unexpected end")?;

        match c {
            '{' => self.parse_object(),
            '[' => self.parse_array(),
            '"' => self.parse_string(),
            't' | 'f' => self.parse_bool(),
            'n' => self.parse_null(),
            '-' | '0'..='9' => self.parse_number(),
            _ => Err("Invalid JSON value".into()),
        }
    }



    fn peek(&self) -> Option<char>{
        // let c = self.data.as_bytes().get(self.pos).unwrap();
        // Some(*c as char)

        self.data
            .as_bytes()
            .get(self.pos)
            .map(|b| *b as char)
    }

    fn skip_whitespace(&mut self){
        while let Some(b) = self.data.as_bytes().get(self.pos) {
            match b {
                b' ' | b'\n' | b'\t' | b'\r' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.expect('{')?;
        self.skip_whitespace();
        let mut map = HashMap::<String, JsonValue>::new();
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok(JsonValue::Object(map));
        }

        loop {
            self.skip_whitespace();
            let key = match self.parse_string()?{
                JsonValue::String(s) => s,
                _ => return Err("Object key must be string".into()),
            };
            self.skip_whitespace();

            self.expect(':')?;
            self.skip_whitespace();

            let value = self.parse_value()?;
            map.insert(key, value);
            self.skip_whitespace();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    continue;
                }
                Some('}') => {
                    self.pos += 1;
                    break;
                },
                _ => return Err("Expected ',' or '}' in object".into()),
            }
        }
        Ok(JsonValue::Object(map))
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.expect('[')?;
        self.skip_whitespace();
        let mut array = Vec::new();
        if self.peek() == Some(']') {
            self.pos += 1;
            return Ok(JsonValue::Array(array));
        }

        loop{
            self.skip_whitespace();
            let value = self.parse_value()?;
            array.push(value);
            self.skip_whitespace();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    self.skip_whitespace();
                    continue;
                }
                Some(']') => {
                    self.pos += 1;
                    break;
                },
                _ => return Err("Expected ',' or ']' in array".into()),
            }
        }
        Ok(JsonValue::Array(array))

    }

    fn parse_string(&mut self) -> Result<JsonValue, String> {
        // self.expect('"')?;
        // let mut result = String::new();
        // loop{
        // if self.peek() == Some('"') {
        //     self.pos += 1;
        //     return Ok(JsonValue::String(key));
        // }
        //     result.push(self.peek().unwrap());
        // }

        self.expect('"')?;
        let mut result = String::new();

        while let Some(c) = self.peek() {
            if c == '"' {
                self.pos += 1;
                return Ok(JsonValue::String(result));
            }

            result.push(c);
            self.pos += 1;
        }

        Err("Unterminated string".into())
    }

    fn parse_bool(&mut self) -> Result<JsonValue, String> {


        if self.data[self.pos..].starts_with("true"){

            self.pos += 4;
            return Ok(JsonValue::Bool(true));
        }else if self.data[self.pos..].starts_with("false"){

            self.pos += 5;
            return Ok(JsonValue::Bool(false));
        }


        Err("Expected boolean \"true\" or \"false\" in boolean".to_string())

    }

    fn parse_null(&mut self) -> Result<JsonValue, String> {
        if self.data[self.pos..].starts_with("null") {
            self.pos += 4;
            Ok(JsonValue::Null)
        } else {
            Err("Unterminated null string in boolean".to_string())
        }
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        self.skip_whitespace();
        let mut number: f64;
        let mut str_number = String::new();
        let mut is_negative = false;

        if let Some('-') = self.peek() {
            is_negative = true;
            self.pos += 1;
        }

        let mut has_digit = false;
        while let Some(c) = self.peek() {
            match c {
                '0'..='9' => { has_digit = true; str_number.push(c); self.pos +=1; }
                '.' => { str_number.push(c); self.pos +=1; }
                'e' | 'E' | '+' | '-' => { str_number.push(c); self.pos +=1; } // optional scientific notation
                ',' | ']' | '}' | ' ' | '\n' | '\r' | '\t' => break, // end of number
                _ => return Err(format!("Unexpected char '{}' in number", c)),
            }

        }

        if !has_digit {
            return Err("Expected number, got nothing".to_string());
        }
        number = str_number.parse::<f64>().expect("Invalid number");
        if is_negative {number = -number;};
        Ok(JsonValue::Number(number))

    }

    fn expect(&mut self, expected: char) -> Result<(), String> {
        match self.peek() {
            Some(c) if c == expected => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(format!("Expected '{}'", expected)),
        }

    }

}



