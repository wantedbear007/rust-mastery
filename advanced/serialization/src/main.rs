// ============================================================================
// Serde Serialization: Derive, Custom, and Advanced Patterns
// ============================================================================
//
// Serde is Rust's premier serialization framework. It provides a way to
// convert Rust data structures to/from various formats (JSON, YAML, TOML,
// BSON, MessagePack, etc.) using the same Serialize/Deserialize traits.
//
// Architecture:
//
//   ┌─────────────────┐         ┌─────────────────┐
//   │   Rust Struct    │         │    JSON String   │
//   │   Person {       │         │   {"name":...}   │
//   │     name, age    │ ◄─────► │                  │
//   │   }              │  serde  │                  │
//   └─────────────────┘         └─────────────────┘
//         │                           │
//         ▼                           ▼
//   impl Serialize              serde_json::to_string()
//   impl Deserialize            serde_json::from_str()

use serde::{Deserialize, Serialize};
use serde_json;
use std::fmt;

// ═══════════════════════════════════════════════════════════════════════════
// 1. Basic #[derive(Serialize, Deserialize)]
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Serialize, Deserialize)]
struct BasicUser {
    id: u64,
    username: String,
    active: bool,
}

fn demo_basic_derive() {
    println!();
    println!("═══ Basic Serialize/Deserialize ═══");

    let user = BasicUser {
        id: 1,
        username: "alice".into(),
        active: true,
    };

    // Serialize to JSON string
    let json = serde_json::to_string(&user).unwrap();
    println!("  Serialized: {json}");

    // Deserialize back
    let deserialized: BasicUser = serde_json::from_str(&json).unwrap();
    println!("  Deserialized: {deserialized:?}");
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. Renaming Fields (#[serde(rename = "...")])
// ═══════════════════════════════════════════════════════════════════════════
// Use when Rust field names don't match the serialized format.
// Common cases: JSON uses snake_case but Rust uses camelCase, or vice versa.

#[derive(Debug, Serialize, Deserialize)]
struct RenamedUser {
    #[serde(rename = "user_id")]
    id: u64,
    #[serde(rename = "full_name")]
    name: String,
    #[serde(rename = "is_admin")]
    admin: bool,
}

fn demo_rename() {
    println!();
    println!("═══ Renaming Fields ═══");
    println!("serde(rename = \"...\") changes the field name in serialized output.");

    let user = RenamedUser {
        id: 2,
        name: "Bob".into(),
        admin: true,
    };

    let json = serde_json::to_string_pretty(&user).unwrap();
    println!("  {json}");
    // Output: uses "user_id", "full_name", "is_admin" instead of Rust field names

    // Deserialize with renamed fields
    let json_input = r#"{"user_id":3,"full_name":"Charlie","is_admin":false}"#;
    let deserialized: RenamedUser = serde_json::from_str(json_input).unwrap();
    println!("  Deserialized: {deserialized:?}");
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. Skipping Fields (#[serde(skip)])
// ═══════════════════════════════════════════════════════════════════════════
// Skip fields during serialization and/or deserialization.

#[derive(Debug, Serialize, Deserialize)]
struct SkippedFields {
    name: String,
    #[serde(skip)] // Skip BOTH serializing and deserializing
    computed_hash: String,
    #[serde(skip_serializing)] // Only skip when serializing
    cached_data: String,
    #[serde(skip_deserializing)] // Only skip when deserializing
    #[serde(default = "default_version")]
    version: u32,
}

fn default_version() -> u32 {
    1
}

fn demo_skip() {
    println!();
    println!("═══ Skipping Fields ═══");
    println!("serde(skip) excludes fields from serialization/deserialization.");

    let data = SkippedFields {
        name: "Test".into(),
        computed_hash: "abc123".into(),
        cached_data: "expensive computation".into(),
        version: 2,
    };

    let json = serde_json::to_string_pretty(&data).unwrap();
    println!("  Serialized (computed_hash omitted, cached_data omitted):");
    println!("  {json}");

    // Deserialize: version will use default because it's skip_deserializing
    let json_input = r#"{"name":"Test"}"#;
    let deserialized: SkippedFields = serde_json::from_str(json_input).unwrap();
    println!("  Deserialized (version = default = 1): {deserialized:?}");
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. Default Values (#[serde(default)])
// ═══════════════════════════════════════════════════════════════════════════
// When a field is missing during deserialization, use its Default or a custom fn.

#[derive(Debug, Serialize, Deserialize)]
struct DefaultValues {
    name: String,
    #[serde(default)] // Use Default::default() (0 for u32, false for bool, etc.)
    age: u32,
    #[serde(default = "default_country")]
    country: String,
    #[serde(default)]
    tags: Vec<String>,
}

fn default_country() -> String {
    "Unknown".into()
}

fn demo_default() {
    println!();
    println!("═══ Default Values ═══");
    println!("serde(default) provides fallback values for missing fields.");

    // JSON missing age, country, and tags.
    let json_input = r#"{"name":"Alice"}"#;
    let user: DefaultValues = serde_json::from_str(json_input).unwrap();
    println!("  Deserialized: {user:?}");
    println!("  age=0 (default), country='Unknown' (custom), tags=[] (default)");
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. Flatten (#[serde(flatten)])
// ═══════════════════════════════════════════════════════════════════════════
// Flatten inlines the fields of another struct into the parent's serialization.
// Useful for composition without nesting.

#[derive(Debug, Serialize, Deserialize)]
struct Address {
    street: String,
    city: String,
    zip: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PersonWithAddress {
    name: String,
    #[serde(flatten)]
    address: Address,
}

fn demo_flatten() {
    println!();
    println!("═══ Flatten ═══");
    println!("serde(flatten) inlines the field's fields into the parent.");

    let person = PersonWithAddress {
        name: "Alice".into(),
        address: Address {
            street: "123 Main St".into(),
            city: "Springfield".into(),
            zip: "12345".into(),
        },
    };

    let json = serde_json::to_string_pretty(&person).unwrap();
    println!("  {json}");
    println!("  (street, city, zip are at the TOP level, not nested under 'address')");

    // Deserialize: works because the fields are at the same level.
    let json_input = r#"{"name":"Bob","street":"456 Oak","city":"Metropolis","zip":"67890"}"#;
    let deserialized: PersonWithAddress = serde_json::from_str(json_input).unwrap();
    println!("  Deserialized: {deserialized:?}");
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. Enum Serialization (#[serde(tag = "...")])
// ═══════════════════════════════════════════════════════════════════════════
// Serde provides several strategies for serializing enums:
//   - Adjacently tagged (default): {"variant": {"field": value}}
//   - Internally tagged: {"type": "variant", "field": value}
//   - Untagged: just the fields, no variant name

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")] // Internally tagged: "type": "variant_name"
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)] // No tag: just the variant's fields
enum UntaggedValue {
    Int(i32),
    Text(String),
    Float(f64),
}

fn demo_enum_serialization() {
    println!();
    println!("═══ Enum Serialization ═══");
    println!("serde supports multiple enum representations.");

    let circle = Shape::Circle { radius: 5.0 };
    let json = serde_json::to_string_pretty(&circle).unwrap();
    println!("  Shape (tagged): {json}");
    // {"type":"Circle","radius":5.0}

    let rect = Shape::Rectangle {
        width: 3.0,
        height: 4.0,
    };
    let json = serde_json::to_string_pretty(&rect).unwrap();
    println!("  Shape (tagged): {json}");

    // Untagged enum
    let values: Vec<UntaggedValue> = vec![
        UntaggedValue::Int(42),
        UntaggedValue::Text("hello".into()),
        UntaggedValue::Float(3.14),
    ];
    let json = serde_json::to_string_pretty(&values).unwrap();
    println!("  Untagged values: {json}");

    // Deserialize tagged
    let json_input = r#"{"type":"Circle","radius":2.5}"#;
    let shape: Shape = serde_json::from_str(json_input).unwrap();
    println!("  Deserialized shape: {shape:?}");
}

// ═══════════════════════════════════════════════════════════════════════════
// 7. Custom Serialize Implementation
// ═══════════════════════════════════════════════════════════════════════════
// When #[derive(Serialize)] doesn't give you enough control,
// implement Serialize manually.

/// A hex color (e.g., #FF0000 for red).
struct HexColor {
    r: u8,
    g: u8,
    b: u8,
}

impl Serialize for HexColor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Serialize as a hex string like "#FF0000"
        let hex = format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b);
        serializer.serialize_str(&hex)
    }
}

/// Manual Deserialize implementation.
impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HexColorVisitor;

        impl<'de> serde::de::Visitor<'de> for HexColorVisitor {
            type Value = HexColor;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("a hex color string like #FF0000")
            }

            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<HexColor, E> {
                if v.len() != 7 || !v.starts_with('#') {
                    return Err(E::custom("invalid hex color format"));
                }
                let r = u8::from_str_radix(&v[1..3], 16).map_err(E::custom)?;
                let g = u8::from_str_radix(&v[3..5], 16).map_err(E::custom)?;
                let b = u8::from_str_radix(&v[5..7], 16).map_err(E::custom)?;
                Ok(HexColor { r, g, b })
            }
        }

        deserializer.deserialize_str(HexColorVisitor)
    }
}

fn demo_custom_serialize() {
    println!();
    println!("═══ Custom Serialize/Deserialize ═══");

    let color = HexColor { r: 255, g: 0, b: 128 };

    // Serialize with custom format
    let json = serde_json::to_string(&color).unwrap();
    println!("  Custom Serialize: {json}"); // "#FF0080"

    // Custom Deserialize
    let json_input = "\"#3366CC\"";
    let deserialized: HexColor = serde_json::from_str(json_input).unwrap();
    println!("  Custom Deserialize: r={}, g={}, b={}", deserialized.r, deserialized.g, deserialized.b);

    println!();
    println!("  Custom Serialize/Deserialize is needed when:");
    println!("    - The format doesn't map directly to Rust fields");
    println!("    - You want validation during deserialization");
    println!("    - You need a different representation (hex vs RGB struct)");
    println!("    - The type is a newtype wrapper with special semantics");
}

// ═══════════════════════════════════════════════════════════════════════════
// 8. JSON Pretty Printing
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Serialize, Deserialize)]
struct NestedData {
    name: String,
    value: f64,
    tags: Vec<String>,
    metadata: std::collections::HashMap<String, String>,
}

fn demo_pretty_printing() {
    println!();
    println!("═══ JSON Pretty Printing ═══");

    let mut metadata = std::collections::HashMap::new();
    metadata.insert("source".into(), "demo".into());
    metadata.insert("version".into(), "1.0".into());

    let data = NestedData {
        name: "Pretty Print Demo".into(),
        value: 3.14159,
        tags: vec!["rust".into(), "serde".into(), "json".into()],
        metadata,
    };

    // Compact JSON (default)
    let compact = serde_json::to_string(&data).unwrap();
    println!("  Compact (to_string):");
    println!("  {compact}");

    // Pretty-printed JSON
    let pretty = serde_json::to_string_pretty(&data).unwrap();
    println!("  Pretty (to_string_pretty):");
    println!("  {pretty}");

    println!("  Use to_string_pretty() for human-readable output.");
    println!("  Use to_string() for wire format (smaller, no whitespace).");
}

// ═══════════════════════════════════════════════════════════════════════════
// 9. Error Handling
// ═══════════════════════════════════════════════════════════════════════════

fn demo_error_handling() {
    println!();
    println!("═══ Serde Error Handling ═══");

    // Valid JSON
    let valid = r#"{"id":1,"username":"alice","active":true}"#;
    match serde_json::from_str::<BasicUser>(valid) {
        Ok(user) => println!("  Valid: {user:?}"),
        Err(e) => println!("  Unexpected error: {e}"),
    }

    // Invalid JSON (missing field)
    let invalid = r#"{"id":1,"username":"alice"}"#; // missing "active"
    match serde_json::from_str::<BasicUser>(invalid) {
        Ok(_) => println!("  Unexpected: parsed with missing field"),
        Err(e) => println!("  Invalid (missing field): {e}"),
    }

    // Invalid JSON syntax
    let bad_syntax = r#"{id:1}"#;
    match serde_json::from_str::<BasicUser>(bad_syntax) {
        Ok(_) => println!("  Unexpected: parsed bad syntax"),
        Err(e) => println!("  Bad syntax: {e}"),
    }

    // Type mismatch
    let type_mismatch = r#"{"id":"not_a_number","username":"alice","active":true}"#;
    match serde_json::from_str::<BasicUser>(type_mismatch) {
        Ok(_) => println!("  Unexpected: parsed type mismatch"),
        Err(e) => println!("  Type mismatch: {e}"),
    }

    println!();
    println!("  Serde errors are highly descriptive.");
    println!("  Use Result<_, serde_json::Error> for proper error handling.");
    println!("  Combine with anyhow or thiserror in real applications.");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("═══ Serde Serialization in Rust ═══");
    println!("This module demonstrates serde derive, custom impl, and patterns.");

    demo_basic_derive();
    demo_rename();
    demo_skip();
    demo_default();
    demo_flatten();
    demo_enum_serialization();
    demo_custom_serialize();
    demo_pretty_printing();
    demo_error_handling();

    println!();
    println!("═══ Summary ═══");
    println!("✓ #[derive(Serialize, Deserialize)] for automatic impl");
    println!("✓ #[serde(rename)] to control field names in serialized form");
    println!("✓ #[serde(skip)] to exclude fields");
    println!("✓ #[serde(default)] for missing field defaults");
    println!("✓ #[serde(flatten)] to inline nested struct fields");
    println!("✓ #[serde(tag/untagged)] for enum representations");
    println!("✓ Manual Serialize/Deserialize for custom formats");
    println!("✓ to_string_pretty() for human-readable JSON");
    println!("✓ Rich error messages for debugging deserialization issues");
}
