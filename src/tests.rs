use std::collections::HashMap;
use crate::parsy::Parsy;
use crate::core::json_value::JsonValue;

#[test]
fn test_parse_empty_object() {
    let mut parser = Parsy::from_str("{}").unwrap();
    let value = parser.parse().unwrap();
    match value {
        JsonValue::Object(map) => assert!(map.is_empty()),
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_parse_simple_object() {
    let mut parser = Parsy::from_str(r#"{"name":"George"}"#).unwrap();
    let value = parser.parse().unwrap();
    match value {
        JsonValue::Object(map) => {
            assert_eq!(map.len(), 1);
            assert_eq!(map.get("name").unwrap(), &JsonValue::String("George".to_string()));
        }
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_parse_simple_array() {
    let mut parser = Parsy::from_str(r#"["a", "b", "c"]"#).unwrap();
    let value = parser.parse().unwrap();
    match value {
        JsonValue::Array(vec) => {
            assert_eq!(vec.len(), 3);
            assert_eq!(vec[0], JsonValue::String("a".to_string()));
            assert_eq!(vec[1], JsonValue::String("b".to_string()));
            assert_eq!(vec[2], JsonValue::String("c".to_string()));
        }
        _ => panic!("Expected Array"),
    }
}
#[test]
fn test_parse_boolean_and_null() {
    let mut parser_true = Parsy::from_str("true").unwrap();
    assert_eq!(parser_true.parse().unwrap(), JsonValue::Bool(true));

    let mut parser_false = Parsy::from_str("false").unwrap();
    assert_eq!(parser_false.parse().unwrap(), JsonValue::Bool(false));

    let mut parser_null = Parsy::from_str("null").unwrap();
    assert_eq!(parser_null.parse().unwrap(), JsonValue::Null);
}
#[test]
fn test_parse_nested() {
    let json = r#"{
        "name": "George",
        "skills": ["Rust", "C++"],
        "age": 21,
        "married": false,
        "pet": null
    }"#;

    let mut parser = Parsy::from_str(json).unwrap();
    let value = parser.parse().unwrap();

    match value {
        JsonValue::Object(map) => {
            assert_eq!(map.get("name").unwrap(), &JsonValue::String("George".to_string()));
            assert_eq!(map.get("skills").unwrap(), &JsonValue::Array(vec![
                JsonValue::String("Rust".to_string()),
                JsonValue::String("C++".to_string())
            ]));
            assert_eq!(map.get("age").unwrap(), &JsonValue::Number(21.0));
            assert_eq!(map.get("married").unwrap(), &JsonValue::Bool(false));
            assert_eq!(map.get("pet").unwrap(), &JsonValue::Null);
        },
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_valid_file() {

    let path = "tests/step1/valid.json";


    let result = Parsy::from_file(path);

    assert!(result.is_ok(), "Expected error for empty file, but got Ok");
}
#[test]
fn test_empty_file() {

    let path = "tests/step1/invalid.json";


    let result = Parsy::from_file(path);

    assert!(result.is_err(), "Expected error for empty file, but got Ok");
}
#[test]
fn test_step_2_invalid() {
    let path = "tests/step2/invalid2.json";
    let mut parser = Parsy::from_file(path).expect("Cannot read the file");
    let result = parser.parse();
    assert!(result.is_err(), "Expected error for invalid JSON, but got Ok");

}
#[test]
fn test_valid_json_file() {
    let path = "tests/step2/valid.json"; // الملف اللي فيه JSON صالح

    let mut parser = Parsy::from_file(path).expect("Cannot read the file");

    let result = parser.parse();

    assert!(result.is_ok(), "Expected Ok for valid JSON, but got Err");

    let json = result.unwrap();
    match json {
        JsonValue::Object(map) => {
            assert_eq!(map.get("key").unwrap(), &JsonValue::String("value".to_string()));
        }
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_valid2_json_file() {
    let path = "tests/step2/valid2.json"; // الملف اللي فيه JSON صالح

    let mut parser = Parsy::from_file(path).expect("Cannot read the file");

    let result = parser.parse();

    assert!(result.is_ok(), "Expected Ok for valid JSON, but got Err");

    let json = result.unwrap();
    match json {
        JsonValue::Object(map) => {
            assert_eq!(map.get("key").unwrap(), &JsonValue::String("value".to_string()));
        }
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_invalid_3(){
    let path = "tests/step3/invalid.json";
    let mut parser = Parsy::from_file(path).expect("Cannot read the file");
    let result = parser.parse();
    assert!(result.is_err(), "Expected error for invalid 3");
}
#[test]
fn test_valid_3(){
    let path = "tests/step3/valid.json";
    let mut parser = Parsy::from_file(path).expect("Cannot read the file");
    let result = parser.parse();
    assert!(result.is_ok(), "Expected Ok for valid JSON, but got Err");
    let json = result.unwrap();
    match json {
        JsonValue::Object(map) => {
            assert_eq!(map.get("key1").unwrap(), &JsonValue::Bool(true));
            assert_eq!(map.get("key2").unwrap(), &JsonValue::Bool(false));
            assert_eq!(map.get("key3").unwrap(), &JsonValue::Null);
            assert_eq!(map.get("key4").unwrap(), &JsonValue::String("value".to_string()));
            assert_eq!(map.get("key5").unwrap(), &JsonValue::Number(101.0));
        }
        _ => panic!("Expected Object"),
    }
}
#[test]
fn test_invalid_4(){
    let path = "tests/step4/invalid.json";
    let mut parser = Parsy::from_file(path).expect("Cannot read the file");
    let result = parser.parse();
    assert!(result.is_err(), "Expected error for invalid 4");
}
#[test]
fn test_valid_json_nested_files() {
    // ملف فاضي object / array
    let path1 = "tests/step4/valid.json";
    let mut parser1 = Parsy::from_file(path1).expect("Cannot read file");
    let result1 = parser1.parse();
    assert!(result1.is_ok(), "Expected Ok for first nested file");

    let json1 = result1.unwrap();
    match json1 {
        JsonValue::Object(map) => {
            assert_eq!(map.get("key").unwrap(), &JsonValue::String("value".to_string()));
            assert_eq!(map.get("key-n").unwrap(), &JsonValue::Number(101.0));
            assert_eq!(map.get("key-o").unwrap(), &JsonValue::Object(HashMap::new()));
            assert_eq!(map.get("key-l").unwrap(), &JsonValue::Array(vec![]));
        }
        _ => panic!("Expected Object"),
    }

    // ملف مع nested object و array
    let path2 = "tests/step4/valid2.json";
    let mut parser2 = Parsy::from_file(path2).expect("Cannot read file");
    let result2 = parser2.parse();
    assert!(result2.is_ok(), "Expected Ok for second nested file");

    let json2 = result2.unwrap();
    match json2 {
        JsonValue::Object(map) => {
            assert_eq!(map.get("key").unwrap(), &JsonValue::String("value".to_string()));
            assert_eq!(map.get("key-n").unwrap(), &JsonValue::Number(101.0));

            // nested object
            if let JsonValue::Object(inner) = map.get("key-o").unwrap() {
                assert_eq!(inner.get("inner key").unwrap(), &JsonValue::String("inner value".to_string()));
            } else {
                panic!("key-o should be an Object");
            }

            // array
            if let JsonValue::Array(arr) = map.get("key-l").unwrap() {
                assert_eq!(arr[0], JsonValue::String("list value".to_string()));
            } else {
                panic!("key-l should be an Array");
            }
        }
        _ => panic!("Expected Object"),
    }
}
