# 🦀 Fundamentos de Rust — Variables, Tipos, Condicionales y Axum

> Una guía práctica para desarrolladores que comienzan con Rust.

---

## Tabla de Contenido

1. [Declaración de Variables](#1-declaración-de-variables)
2. [Tipos Escalares](#2-tipos-escalares)
3. [Tipos Compuestos](#3-tipos-compuestos)
4. [Tipos de Cadena (String)](#4-tipos-de-cadena-string)
5. [Tipos Especiales / Librería Estándar](#5-tipos-especiales--librería-estándar)
6. [Inferencia de Tipos y Casting](#6-inferencia-de-tipos-y-casting)
7. [Condicionales](#7-condicionales)
8. [Introducción a Axum](#8-introducción-a-axum)

---

## 1. Declaración de Variables

En Rust, las variables son **inmutables por defecto**. Esta es una garantía de seguridad clave del lenguaje.

```rust
let x = 10;          // inmutable — no se puede reasignar
let mut y = 5;       // mutable — sí se puede reasignar
y = 20;              // ✅ válido

const MAX: u32 = 100_000; // constante — siempre inmutable, requiere anotación de tipo
```

### Sombreado (Shadowing)

Puedes volver a declarar una variable con el mismo nombre. A diferencia de `mut`, el *shadowing* permite **cambiar el tipo**.

```rust
let spaces = "   ";        // &str
let spaces = spaces.len(); // usize — ¡completamente válido!
```

| Característica | `let` inmutable | `let mut` | `const` | Shadowing |
|---|---|---|---|---|
| Reasignable | ❌ | ✅ | ❌ | ✅ (nuevo binding) |
| Cambia de tipo | ❌ | ❌ | ❌ | ✅ |
| Requiere anotar tipo | ❌ | ❌ | ✅ | ❌ |
| Ámbito | local | local | global/local | local |

---

## 2. Tipos Escalares

Rust tiene cuatro tipos escalares principales: enteros, flotantes, booleanos y caracteres.

### Enteros

| Tipo | Tamaño | Rango |
|------|--------|-------|
| `i8` | 8-bit con signo | −128 a 127 |
| `u8` | 8-bit sin signo | 0 a 255 |
| `i32` | 32-bit con signo | −2,147,483,648 a 2,147,483,647 |
| `u32` | 32-bit sin signo | 0 a 4,294,967,295 |
| `i64` | 64-bit con signo | rango muy grande |
| `u64` | 64-bit sin signo | aún mayor |
| `isize` / `usize` | depende de la plataforma | usado para indexar |

El tipo entero inferido por defecto es **`i32`**.

```rust
let a: i32  = -42;
let b: u64  = 1_000_000;  // _ es un separador visual
let c: u8   = 0xff;       // literal hexadecimal
let d: u8   = 0b0101;     // literal binario
```

### Flotantes

```rust
let x: f32 = 3.14;            // 32-bit, ~6 dígitos decimales de precisión
let y: f64 = 3.14159265358;   // 64-bit, tipo por defecto, ~15 dígitos
```

### Booleano

```rust
let t: bool = true;
let f: bool = false;
```

### Carácter

`char` es un **Valor Escalar Unicode de 4 bytes** — ¡no solo ASCII!

```rust
let letra: char = 'Z';
let emoji: char = '🦀';   // totalmente válido
let chino: char = '中';
```

---

## 3. Tipos Compuestos

### Tupla

- Longitud fija, puede mezclar tipos
- Acceso con `.0`, `.1`, … o destructuring

```rust
let tup: (i32, f64, bool) = (500, 6.4, true);
let (n, d, b) = tup;      // destructuring
println!("{}", tup.0);    // acceso directo
```

### Array

- Longitud fija, tipo único, **almacenado en la pila (stack)**
- Usa `Vec` cuando necesitas una lista que crezca

```rust
let arr: [i32; 5] = [1, 2, 3, 4, 5];
let ceros = [0_i32; 8];   // atajo: 8 ceros
println!("{}", arr[0]);
```

---

## 4. Tipos de Cadena (String)

| Tipo | Almacenamiento | Mutable | Propietario |
|------|---------------|---------|-------------|
| `&str` | normalmente estático | ❌ | ❌ |
| `String` | heap | ✅ | ✅ |

```rust
let slice: &str = "hola";                 // literal → &str
let mut s: String = String::from("hola");
s.push_str(", mundo!");                   // modificar en el lugar
let referencia: &str = &s;               // prestar como &str
```

---

## 5. Tipos Especiales / Librería Estándar

### `Vec<T>` — Array dinámico

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
println!("{:?}", v);  // [1, 2]
```

### `Option<T>` — Nullable sin null

Rust **no tiene punteros nulos**. En su lugar se usa `Option`.

```rust
let algo: Option<i32> = Some(42);
let nada: Option<i32> = None;
```

### `Result<T, E>` — Manejo de errores sin excepciones

```rust
let ok:  Result<i32, &str> = Ok(200);
let err: Result<i32, &str> = Err("no encontrado");
```

---

## 6. Inferencia de Tipos y Casting

Rust infiere los tipos en la mayoría de los casos. Usa `as` para conversiones numéricas explícitas.

```rust
let n = 42;             // inferido como i32
let m: u64 = 42;        // u64 explícito
let f: f64 = 9.9;
let i: i32 = f as i32;  // trunca → 9
```

---

## 7. Condicionales

### `if` / `else if` / `else`

```rust
if x < 0 {
    println!("negativo");
} else if x == 0 {
    println!("cero");
} else {
    println!("positivo");
}

// if es una expresión — devuelve un valor
let etiqueta = if x > 0 { "positivo" } else { "no positivo" };
```

### `loop` — Bucle infinito, break con valor de retorno

```rust
let resultado = loop {
    contador += 1;
    if contador == 5 { break contador * 10; }
};
```

### Bucles con etiquetas — break/continue en bucles externos

```rust
'externo: for i in 0..5 {
    for j in 0..5 {
        if i + j == 6 { break 'externo; }
    }
}
```

### `while`

```rust
while n < 100 { n *= 2; }
```

### `for` — El bucle idiomático en Rust

```rust
for i in 0..5  { }          // exclusivo: 0,1,2,3,4
for i in 0..=5 { }          // inclusivo: 0,1,2,3,4,5
for item in &coleccion { }  // iterar por referencia
for (i, item) in coleccion.iter().enumerate() { }
```

Usa `continue` para saltar iteraciones y `break` para salir antes.

### `match` — El poderoso switch de Rust

```rust
match puntaje {
    90..=100 => "A",
    80..=89  => "B",
    _        => "F",   // comodín (catch-all)
}

// Múltiples patrones
match dia {
    1 | 7  => "fin de semana",
    2..=6  => "día laboral",
    _      => "inválido",
}

// Guards — condiciones extra
match par {
    (x, y) if x + y == 0 => println!("opuestos"),
    _                     => println!("otro"),
}

// Binding con @ — capturar el valor que coincide
match num {
    n @ 1..=12  => println!("{} es un mes", n),
    n @ 13..=19 => println!("{} es un adolescente", n),
    n           => println!("{}", n),
}

// Match en Option / Result
match tal_vez {
    Some(v) => println!("tenemos {}", v),
    None    => println!("nada"),
}
```

### `if let` — Match conciso de un solo patrón

```rust
if let Some(max) = config_max {
    println!("el máximo es {}", max);
}
```

### `while let` — Bucle mientras un patrón coincida

```rust
while let Some(tope) = pila.pop() {
    println!("{}", tope);
}
```

### Macro `matches!` — Comprobación booleana de patrón

```rust
let es_letra = matches!(ch, 'a'..='z' | 'A'..='Z');
```

---

## 8. Introducción a Axum

[Axum](https://github.com/tokio-rs/axum) es un **framework web para Rust** construido sobre [Tokio](https://tokio.rs/) (runtime asíncrono) e [Hyper](https://hyper.rs/) (HTTP). Es mantenido por el equipo de Tokio y se enfoca en ergonomía, seguridad de tipos y composabilidad.

### ¿Por qué Axum?

- **Enrutamiento ergonómico** con extractores type-safe
- **Abstracciones de costo cero** — el rendimiento de Rust sin sobrecarga en tiempo de ejecución
- **Integración fluida** con middleware de Tower
- **Soporte async de primera clase** mediante Tokio

### Inicio rápido

Agrega a `Cargo.toml`:

```toml
[dependencies]
axum   = "0.7"
tokio  = { version = "1", features = ["full"] }
```

### Hola Mundo

```rust
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(manejador));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}

async fn manejador() -> &'static str {
    "¡Hola, Axum! 🦀"
}
```

### Conceptos Clave

| Concepto | Descripción |
|---------|-------------|
| `Router` | Define rutas URL y sus manejadores (handlers) |
| Extractors | Extraen datos de las peticiones (parámetros de ruta, JSON, headers…) |
| State | Estado de la aplicación compartido entre handlers |
| Middleware | Capas compatibles con Tower para auth, logging, CORS… |
| `Response` | Cualquier tipo que implemente `IntoResponse` puede ser retornado |

### Ruta con JSON

```rust
use axum::{routing::post, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
struct Usuario { nombre: String, edad: u8 }

async fn crear_usuario(Json(usuario): Json<Usuario>) -> Json<Usuario> {
    Json(usuario)  // devolver el mismo objeto como JSON
}

let app = Router::new().route("/usuarios", post(crear_usuario));
```

Axum es una excelente opción para construir APIs REST, microservicios o incluso aplicaciones web completas en Rust.

---

