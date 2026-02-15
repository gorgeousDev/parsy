

# 🦀 Parsy
![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange)
![Build](https://img.shields.io/badge/build-passing-brightgreen)
![Tests](https://img.shields.io/badge/tests-passing-success)
![License](https://img.shields.io/badge/license-MIT-blue)

> A handcrafted JSON parser written from scratch in pure Rust.
> No `serde`. No parsing libraries. Just raw parsing logic.

---

## 🚀 Overview

**Parsy** is a lightweight recursive-descent JSON parser built entirely in Rust.

This project is designed for:

* 🧠 Deep understanding of parsing
* 🏗 Building structured AST-like data
* ⚙️ Mastering ownership & borrowing
* 🧪 Writing solid unit tests
* 🔍 Implementing clean error handling

It parses JSON text into a strongly-typed internal representation:

```rust
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}
```

---

# ✨ Features

### ✅ Fully Supported

* JSON Objects
* JSON Arrays
* Strings
* Numbers
* Booleans (`true`, `false`)
* `null`
* Nested objects
* Nested arrays
* File-based parsing
* Custom error messages
* Unit test coverage

### ❌ Intentionally Not Using

* `serde`
* `serde_json`
* Regex-based parsing
* External parsing crates

---

# 📦 Installation

Clone the repository:

```bash
git clone https://github.com/yourusername/json-cipher.git
cd json-cipher
```

Build the project:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

---

# 🧪 Example

## Input JSON

```json
{
  "key": "value",
  "number": 101,
  "nested": {
    "inner": "hello"
  },
  "list": ["a", "b", "c"]
}
```

## Usage

```rust
use json_cipher::Parsy;

fn main() -> Result<(), String> {
    let mut parser = Parsy::from_file("data.json")?;
    let json = parser.parse()?;

    println!("{:?}", json);
    Ok(())
}
```

---

# 🏗 Project Architecture

```
src/
 ├── lib.rs
 ├── parser.rs
 ├── json_value.rs
 └── tests.rs
```

### Core Components

| Module          | Responsibility                  |
| --------------- | ------------------------------- |
| `parser.rs`     | Recursive-descent parsing logic |
| `json_value.rs` | JSON data representation        |
| `tests.rs`      | Unit tests                      |
| `lib.rs`        | Public API                      |

---

# 🔍 Parsing Strategy

JSON Cipher uses **recursive descent parsing**:

* `parse_value()`
* `parse_object()`
* `parse_array()`
* `parse_string()`
* `parse_number()`

Whitespace is skipped manually.
Characters are consumed using an internal cursor (`pos`).
Errors are returned as `Result<JsonValue, String>`.

---

# 🧪 Test Coverage

The test suite includes:

* ✅ Valid simple JSON
* ✅ Nested JSON structures
* ✅ Empty objects `{}` and arrays `[]`
* ✅ Boolean handling
* ✅ Null handling
* ❌ Invalid keys
* ❌ Malformed numbers
* ❌ Unexpected delimiters
* ❌ Empty file handling

Run specific test:

```bash
cargo test test_parse_nested
```

Run with full backtrace:

```bash
RUST_BACKTRACE=1 cargo test
```

---

# ⚡ Performance Philosophy

This project prioritizes:

* Clarity over micro-optimizations
* Learning over abstraction
* Explicit parsing logic over magic

Future performance improvements may include:

* Zero-copy string slicing
* Streaming parsing
* Iterator-based tokenizer
* Benchmark suite

---

# 🎯 Learning Outcomes

By building JSON Cipher, you practice:

* Ownership and borrowing
* Pattern matching
* Enum design
* Error propagation (`?`)
* Custom recursive logic
* Test-driven development
* File I/O in Rust

---

# 🔥 Future Roadmap

* [ ] Pretty JSON formatter
* [ ] CLI tool
* [ ] Line/column error reporting
* [ ] Streaming parser
* [ ] JSON validator mode
* [ ] Benchmark comparison vs `serde_json`
* [ ] WASM support
* [ ] Documentation site

---

# 🆚 Comparison with serde_json

| Feature               | JSON Cipher | serde_json |
| --------------------- | ----------- | ---------- |
| Learning friendly     | ✅           | ❌          |
| Production ready      | ⚠️          | ✅          |
| External deps         | ❌           | ✅          |
| Performance optimized | ❌           | ✅          |
| Full spec coverage    | Partial     | Full       |

---

# 🛡 Error Handling

All parsing functions return:

```rust
Result<JsonValue, String>
```

Errors include:

* Unexpected tokens
* Missing delimiters
* Invalid number formats
* Malformed objects
* Incorrect boolean casing
* Trailing commas

---

# 🧠 Why “JSON Cipher”?

Because encrypted data hides structure.

This project does the opposite —
It reveals structure from raw text.

---

# 📜 License

MIT License

---

# 👨‍💻 Author

Built with Rust 🦀, recursion, and valentine broken heart.

---
