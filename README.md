# 🦀 Rust Basics — Variables, Types, Conditionals & Axum

> A practical guide for developers getting started with Rust.

---

## Table of Contents

1. [Variable Declaration](#1-variable-declaration)
2. [Scalar Types](#2-scalar-types)
3. [Compound Types](#3-compound-types)
4. [String Types](#4-string-types)
5. [Special / Standard-Library Types](#5-special--standard-library-types)
6. [Type Inference & Casting](#6-type-inference--casting)
7. [Conditionals](#7-conditionals)
8. [Introduction to Axum](#8-introduction-to-axum)

---

## 1. Variable Declaration

Rust variables are **immutable by default**. This is a key safety guarantee.

```rust
let x = 10;          // immutable — cannot be reassigned
let mut y = 5;       // mutable — can be reassigned
y = 20;              // ✅ OK

const MAX: u32 = 100_000; // constant — always immutable, type required
```

### Shadowing

You can re-declare a variable with the same name. Unlike `mut`, shadowing allows a **type change**.

```rust
let spaces = "   ";        // &str
let spaces = spaces.len(); // usize — completely valid!
```

| Feature | `let` immutable | `let mut` | `const` | Shadowing |
|---|---|---|---|---|
| Reassignable | ❌ | ✅ | ❌ | ✅ (new binding) |
| Type change | ❌ | ❌ | ❌ | ✅ |
| Must annotate type | ❌ | ❌ | ✅ | ❌ |
| Scope | local | local | global/local | local |

---

## 2. Scalar Types

Rust has four primary scalar types: integers, floats, booleans, and characters.

### Integers

| Type | Size | Range |
|------|------|-------|
| `i8` | 8-bit signed | −128 to 127 |
| `u8` | 8-bit unsigned | 0 to 255 |
| `i32` | 32-bit signed | −2,147,483,648 to 2,147,483,647 |
| `u32` | 32-bit unsigned | 0 to 4,294,967,295 |
| `i64` | 64-bit signed | very large range |
| `u64` | 64-bit unsigned | even larger |
| `isize` / `usize` | platform-dependent | used for indexing |

The default inferred integer type is **`i32`**.

```rust
let a: i32  = -42;
let b: u64  = 1_000_000;  // _ is a visual separator
let c: u8   = 0xff;       // hex literal
let d: u8   = 0b0101;     // binary literal
```

### Floats

```rust
let x: f32 = 3.14;            // 32-bit, ~6 decimal digits precision
let y: f64 = 3.14159265358;   // 64-bit, default, ~15 decimal digits
```

### Boolean

```rust
let t: bool = true;
let f: bool = false;
```

### Character

`char` is a **4-byte Unicode Scalar Value** — not just ASCII!

```rust
let letter: char = 'Z';
let emoji:  char = '🦀';   // fully valid
let cjk:    char = '中';
```

---

## 3. Compound Types

### Tuple

- Fixed length, can mix types
- Access with `.0`, `.1`, … or destructuring

```rust
let tup: (i32, f64, bool) = (500, 6.4, true);
let (n, d, b) = tup;          // destructure
println!("{}", tup.0);        // direct access
```

### Array

- Fixed length, single type, **stack-allocated**
- Use `Vec` when you need a growable list

```rust
let arr: [i32; 5] = [1, 2, 3, 4, 5];
let zeros = [0_i32; 8];   // shorthand: 8 zeros
println!("{}", arr[0]);
```

---

## 4. String Types

| Type | Storage | Mutable | Owned |
|------|---------|---------|-------|
| `&str` | usually static/stack | ❌ | ❌ |
| `String` | heap | ✅ | ✅ |

```rust
let slice: &str = "hello";                // string literal → &str
let mut s: String = String::from("hello");
s.push_str(", world!");                   // mutate in place
let back: &str = &s;                      // borrow as &str
```

---

## 5. Special / Standard-Library Types

### `Vec<T>` — Growable Array

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
println!("{:?}", v);  // [1, 2]
```

### `Option<T>` — Nullable without null

Rust has **no null pointers**. Instead, use `Option`.

```rust
let some: Option<i32> = Some(42);
let none: Option<i32> = None;
```

### `Result<T, E>` — Error handling without exceptions

```rust
let ok:  Result<i32, &str> = Ok(200);
let err: Result<i32, &str> = Err("not found");
```

---

## 6. Type Inference & Casting

Rust infers types in most cases. Use `as` for explicit numeric casts.

```rust
let n = 42;             // inferred as i32
let m: u64 = 42;        // explicit u64
let f: f64 = 9.9;
let i: i32 = f as i32;  // truncates → 9
```

---

## 7. Conditionals

### `if` / `else if` / `else`

```rust
if x < 0 {
    println!("negative");
} else if x == 0 {
    println!("zero");
} else {
    println!("positive");
}

// if is an expression — returns a value
let label = if x > 0 { "positive" } else { "non-positive" };
```

### `loop` — Infinite loop, break with a value

```rust
let result = loop {
    counter += 1;
    if counter == 5 { break counter * 10; }
};
```

### Labeled loops — break/continue outer loops

```rust
'outer: for i in 0..5 {
    for j in 0..5 {
        if i + j == 6 { break 'outer; }
    }
}
```

### `while`

```rust
while n < 100 { n *= 2; }
```

### `for` — The idiomatic Rust loop

```rust
for i in 0..5  { }         // exclusive: 0,1,2,3,4
for i in 0..=5 { }         // inclusive: 0,1,2,3,4,5
for item in &collection { } // iterate by reference
for (i, item) in collection.iter().enumerate() { }
```

Use `continue` to skip iterations, `break` to exit early.

### `match` — Rust's super-powered switch

```rust
match score {
    90..=100 => "A",
    80..=89  => "B",
    _        => "F",   // catch-all
}

// Multiple patterns
match day {
    1 | 7  => "weekend",
    2..=6  => "weekday",
    _      => "invalid",
}

// Guards — extra conditions
match pair {
    (x, y) if x + y == 0 => println!("opposites"),
    _                     => println!("other"),
}

// @ binding — capture the matched value
match num {
    n @ 1..=12  => println!("{} is a month", n),
    n @ 13..=19 => println!("{} is a teen", n),
    n           => println!("{}", n),
}

// Match on Option / Result
match maybe {
    Some(v) => println!("got {}", v),
    None    => println!("nothing"),
}
```

### `if let` — Concise single-pattern match

```rust
if let Some(max) = config_max {
    println!("max is {}", max);
}
```

### `while let` — Loop while a pattern matches

```rust
while let Some(top) = stack.pop() {
    println!("{}", top);
}
```

### `matches!` macro — Boolean pattern check

```rust
let is_letter = matches!(ch, 'a'..='z' | 'A'..='Z');
```

---

## 8. Introduction to Axum

[Axum](https://github.com/tokio-rs/axum) is a **web framework for Rust** built on top of [Tokio](https://tokio.rs/) (async runtime) and [Hyper](https://hyper.rs/) (HTTP). It is maintained by the Tokio team and focuses on ergonomics, type safety, and composability.

### Why Axum?

- **Ergonomic routing** with macros and type-safe extractors
- **Zero-cost abstractions** — Rust's performance with no runtime overhead
- **Seamless integration** with Tower middleware
- **First-class async** support via Tokio

### Quick start

Add to `Cargo.toml`:

```toml
[dependencies]
axum   = "0.7"
tokio  = { version = "1", features = ["full"] }
```

### Hello World

```rust
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(handler));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn handler() -> &'static str {
    "Hello, Axum! 🦀"
}
```

### Core Concepts

| Concept | Description |
|---------|-------------|
| `Router` | Defines URL routes and their handlers |
| Extractors | Pull data from requests (path params, JSON body, headers…) |
| State | Shared application state passed to handlers |
| Middleware | Tower-compatible layers for auth, logging, CORS… |
| `Response` | Any type implementing `IntoResponse` can be returned |

### Route with JSON

```rust
use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct User { name: String, age: u8 }

async fn create_user(Json(user): Json<User>) -> Json<User> {
    Json(user)  // echo back as JSON
}

let app = Router::new().route("/users", post(create_user));
```

Axum is an excellent choice for building REST APIs, microservices, or even full web applications in Rust.

---

