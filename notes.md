# Notatki z rustbooka

Pliczek zawiera moje notateczki z rereada [rustbooka](https://rust-book.cs.brown.edu/).

<!--toc:start-->
- [Notatki z rustbooka](#notatki-z-rustbooka)
  - [1. Getting started](#1-getting-started)
  - [2. Programming a guessing game](#2-programming-a-guessing-game)
  - [3. Common Programming Concepts](#3-common-programming-concepts)
    - [Variables and Mutability](#variables-and-mutability)
    - [Data Types](#data-types)
    - [Functions](#functions)
    - [Comments](#comments)
    - [Control flow](#control-flow)
  - [4. Understanding ownership](#4-understanding-ownership)
  - [5. Using Structs to Structure Related Data](#5-using-structs-to-structure-related-data)
<!--toc:end-->

## 1. Getting started

Instalacja i w sumie nic ciekawego.

## 2. Programming a guessing game

- no bądźmy szczerzy.

## 3. Common Programming Concepts

### Variables and Mutability

- Zmienne są podstawowo immutable. Aby umożliwić im zmienność jest keyword `mut`.
- Oczywiście jest to coś innego niż przesłanianie.
- Do stałych `const` bez `let`, wymagana annotacja typu, zwyczajowo capsem
i zasadniczo coś circa `constexpr`.
- zmienne `const` mogą być globalne, `let` nie.
- shadowing działa na scopeach, bez jakichś niespodzianek.

### Data Types

- w release mode nie ma sprawdzania boundów
- tuple:

``` rust
let x: (i32, u8) = (12, 1);
let one = x.1;
```

- array:

```rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
let a = [3; 5];
```

### Functions

- statements vs expressions blah blah funkcje skip

### Comments

- skip

### Control flow

- conditions must be of `bool` type -- no C-like ifs.
- `loop`, `while`, `for`
- loop może zwracać wartość:

```rust
let result = loop {
    counter += 1;

    if counter == 10 {
        break counter * 2; // ; is optional, somewhat like return
    }
};
```

- in `loop`, `break` and `continue` apply to innermost loop, so there are qtyqieies:

```rust
'counting_up: loop {
    loop {
        if remaining == 9 {
            break;
        }
        if count == 2 {
            break 'counting_up;
        }
        remaining -= 1;
    }
    count += 1;
}
```

- `for` jest przyjemniejszy i więcej potrafi niż w C. :

```rust
for number in (1..4).rev() {;}
```

No i potrafi dobrze się bawić iteratorami.

## 4. Understanding ownership

skip. just use common sense. and SOP knowledge.

## 5. Using Structs to Structure Related Data

### Defining and Instantiating Structs

- `struct`y definiujemy bez zaskoczeń z typami (choć trzeba je wymieniać ;-;)

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

- whole struct must be `mut`, not just one field
- if names match, some repetiton can be skipped:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
```

- można za to przy tworzeniu nowych obieków rozrkadać (jak pola
nie implementują `Copy` to invalidujemy te pola (o ile to je kradniemy)) stare:

```rust
let user2 = User {
    email: String::from("another@example.com"),
    ..user1
    };
```

- istnieją tuple structs (czyli nazwane typy tupli??)

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
// ! Color != Point
// black != origin
```

- unit-like structs: do implementacji zachowania bez danych:

```rust
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
}
```

### An Example Program Using Structs

- in `println!` use `:?` with `Debug` on object to prit format all.
- there is also an option to use `dbg!(&obj);` which consumes it, but returns it (its expr).

### Methods

- metody całkiem klasycznie, z nowości nie tworzy ich się w obiekcie
a w specjalnym bloku `impl` który może występować wsm dowolnie:

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}
```

- inside `impl` block `&self` is alias for `self: &Self`.
- methods must have a parameter named `self` of type `Self`
- dla metod są opcje trzy:
  - `self`
  - `&self`
  - `&mut self`
- poza tym nudy
- associated functions są jak metody ale bez `self` -- takie static
- aby je wywołać korzystamy z `type::func()`
- w bolku `impl` `Self` jest aliasem na tym bloku
- method calls są syntactic sugar na normalne wywołania, tj. poniższe są equivalent:

```rust
let mut r = Rectangle { };
let area1 = r.area();
let area2 = Rectangle::area(&r);

```

- nie ma pointer operacji, a rust sam robi wiele rzeczy:

```rust
let r = &mut Box::new(Rectangle { 
    width: 1,
    height: 2
});
let area1 = r.area();
let area2 = Rectangle::area(&**r);
```

- Rust will add two dereferences (once for the mutable reference, once for the box) and then one immutable borrow because area expects &Rectangle. Note that this is also a situation where a mutable reference is “downgraded” into a shared reference, like we discussed in Chapter 4.2. Conversely, you would not be allowed to call set_width on a value of type &Rectangle or &Box<Rectangle>.
- methods and ovnership
TODO: skipped

## 6. Enums

## 7. Packages, Crates and Modules

## 8. Common Collections

## 9. Error Handling

## 10. Generic types, traits, and Lifetimes

## 11. Writing Automated Test

## 13. Functional Language Features

## 14. More about Cargo and Crates.oi

## 15. Smart Pointers

## 16. Fearless Concurrency

## 17. Fundamentals of Async

## 18. OOP

## 19. Pattern matching

## 20. Advanced Features
