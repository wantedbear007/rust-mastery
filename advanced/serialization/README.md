# Serialization with Serde

## Module Overview

This module covers **Serde** (Serialization/Deserialization), Rust's premier framework for converting data between Rust structures and various interchange formats. Serde's approach is unique: it defines a serialization data model and uses traits (`Serialize` and `Deserialize`) to map Rust types to that model, allowing any format (JSON, YAML, TOML, BSON, MessagePack, etc.) to share the same type infrastructure.

## Theory

### Why Serde?

Most languages require separate serialization libraries for each output format. Serde decouples the **data model** from the **format**:

```
            ┌──────────────┐
            │  Rust struct │
            └──────┬───────┘
                   │
         ┌─────────▼─────────┐
         │  Serialize trait  │
         │  (data model)     │
         └─────────┬─────────┘
                   │
    ┌──────────────┼──────────────┐
    │              │              │
    ▼              ▼              ▼
┌────────┐  ┌──────────┐  ┌──────────┐
│  JSON  │  │   YAML   │  │ Message  │
│        │  │          │  │  Pack    │
└────────┘  └──────────┘  └──────────┘
```

The `Serialize` trait converts a Rust type into Serde's data model. A **serializer** (e.g., `serde_json::Serializer`) then converts that data model into a specific format.

### The Data Model

Serde's intermediate data model includes these primitive types:
- `bool`, `i8`–`i128`, `u8`–`u128`, `f32`, `f64`, `char`, `string`
- `byte_array` (for binary data)
- `option` (nullable values)
- `unit` (empty/nil)
- `newtype_struct` (tuple structs)
- `seq` (sequences like `Vec`)
- `tuple` (fixed-size sequences)
- `map` (key-value collections)
- `struct` (named fields)
- `enum` (variants with optional data)

### Basic Usage

```rust
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: u64,
    name: String,
    email: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    phone: Option<String>,
}

let user = User {
    id: 1,
    name: "Alice".into(),
    email: "alice@example.com".into(),
    tags: vec!["rust".into(), "developer".into()],
    phone: None,
};

// Serialize to JSON string
let json = serde_json::to_string(&user).unwrap();
println!("{json}");

// Deserialize from JSON string
let deserialized: User = serde_json::from_str(&json).unwrap();
```

### Attribute Customization

Serde provides attributes to control serialization behavior:

```rust
#[derive(Serialize, Deserialize)]
struct Config {
    #[serde(rename = "database_url")]     // rename for the serialized format
    db_url: String,

    #[serde(default = "default_timeout")] // default value when field is missing
    timeout_secs: u64,

    #[serde(skip_serializing_if = "Vec::is_empty")]
    options: Vec<String>,

    #[serde(flatten)]                     // inline nested fields
    metadata: Metadata,

    #[serde(untagged)]                    // enum: try each variant in order
    value: MyEnum,
}
```

### Custom Serialization

For types that don't derive `Serialize`/`Deserialize` (e.g., foreign types), implement the traits manually:

```rust
use serde::{Serialize, Serializer, Deserialize, Deserializer};
use std::time::SystemTime;

impl Serialize for SystemTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let duration = self.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        serializer.serialize_u64(duration.as_secs())
    }
}

impl<'de> Deserialize<'de> for SystemTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let secs = u64::deserialize(deserializer)?;
        Ok(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs))
    }
}
```

### Binary Formats

Beyond JSON, Serde supports efficient binary formats:

```rust
use serde::{Serialize, Deserialize};
use bincode;

let data = MyStruct { /* ... */ };
let encoded: Vec<u8> = bincode::serialize(&data).unwrap();
let decoded: MyStruct = bincode::deserialize(&encoded).unwrap();
```

Use binary formats for:
- **Performance** — bincode is ~10x faster than JSON for large payloads
- **Size** — MessagePack, CBOR, and bincode produce much smaller output
- **Schema** — Protocol Buffers (protobuf) for versioned, cross-language schemas

### Versioning with Serde

As your schema evolves, use `#[serde(default)]` for backward compatibility:

```rust
// v1 struct
#[derive(Deserialize)]
struct UserV1 {
    name: String,
}

// v2 struct — adds email field with default
#[derive(Deserialize)]
struct UserV2 {
    name: String,
    #[serde(default)]
    email: String,
}

// v1 data can still be deserialized as v2!
```

## Common Mistakes

1. **Not handling unknown fields** — By default, Serde ignores unknown fields during deserialization. Use `#[serde(deny_unknown_fields)]` to catch typos.
2. **Forgetting `serde` feature flags** — Many crates require `features = ["serde"]` to enable serialization support.
3. **Overly large JSON output** — Use `#[serde(skip_serializing_if)]` and `#[serde(flatten)]` wisely to reduce output size.
4. **Recursive types without Box** — `#[derive(Serialize)]` on recursive types requires `Box` to enable serialization.
5. **Inefficient binary serialization** — For performance-critical code, consider custom serialization instead of derive.

## Related Modules

- **database** — Storing and retrieving Serde-serialized data with sqlx
- **web_server** — JSON request/response handling with Axum
- **memory_management** — Efficient encoding for network transmission
- **proc_macros** — How `#[derive(Serialize, Deserialize)]` generates code

## Learning Outcomes

- Derive `Serialize` and `Deserialize` for custom types
- Control serialization behavior with attributes
- Implement custom serialization for foreign or complex types
- Use binary formats for performance-sensitive code
- Handle schema evolution with version-tolerant deserialization

## Interview Questions

1. How does Serde separate the data model from the format?
2. What is the difference between `#[serde(rename)]` and `#[serde(rename_all)]`?
3. How do you handle optional fields during deserialization?
4. What is `#[serde(flatten)]` and when would you use it?
5. How does `#[serde(untagged)]` work for enums?
6. What is the `Serializer` trait and how does it differ from `Serialize`?
7. How would you serialize a `HashMap<String, Vec<u8>>` efficiently?

## Keywords

`serde`, `Serializer`, `Deserializer`, `Serialize`, `Deserialize`, `serde_json`, `bincode`, `MessagePack`, `CBOR`, `TOML`, `YAML`, `JSON`, `#[serde(rename)]`, `#[serde(default)]`, `#[serde(skip_serializing_if)]`, `#[serde(flatten)]`, `#[serde(untagged)]`, `#[serde(deny_unknown_fields)]`, `data model`, `serialization`, `deserialization`, `format`, `schema evolution`, `versioning`
