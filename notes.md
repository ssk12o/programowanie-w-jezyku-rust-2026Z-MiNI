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

- można za to przy tworzeniu nowych obiektów rozrkadać (jak pola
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

- in `println!` use `:?` with `Debug` on object to print format all.
- there is also an option to use `dbg!(&obj);` which consumes it,
but returns it (it is expression).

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
- methods and ownership
<!-- TODO: skipped -->

## 6. Enums

### Defining an Enum

- W ruscie `enum`y są fajne, bo mogą robić wiele fajnych rzeczy...
nie mniej są przy tym słabymi enumami xD
- `Enum` może trzymać w sobie dane:

```rust
enum IpAddr {
    V4(String),
    V6(String),
}
let home = IpAddr::V4(String::from("127.0.0.1"));
let loopback = IpAddr::V6(String::from("::1"));

```

- W tym też te złożone:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}
```

- enumy są też jak structy pod tym względem że mają metody:

```rust
impl Message {
    fn call(&self) {
        // method body would be defined here
    }
}
let m = Message::Write(String::from("hello"));
m.call();
```

- `Option` enum:

```rust

enum Option<T> {
    None,
    Some(T),
}
```

- warto zerknąć [tutaj](https://doc.rust-lang.org/std/option/enum.Option.html)
aby dowiedzieć się więcej o `Option`.

### The match Control Flow Construct

- `match` może przechwytywać wartości i z nich korzystać:

```rust
#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!");
            25
        }
    }
}
```

- `match`es are exhaustive

- można korzystać zbiorczych zbiórek:

```rust
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        other => reroll(),
        // _ => () -- lub nawet tak, olewając wszystko
    }

```

- `match` and ownership:

```rust
match opt {
    Some(s) => takes ovnership of s
    Some(_) => dosent take it
}
```

- Idiomatically:

```rust
let opt: Option<String> = 
    Some(String::from("Hello world"));

// opt became &opt
match &opt {
    Some(s) => println!("Some: {}", s),
    None => println!("None!")
};
```

### Concise Control Flow with if let and let...else

- `if let` can be used to handle values of `match` of one type.

- for example, instead of this:

```rust
let config_max = Some(3u8);
match config_max {
    Some(max) => println!("The maximum is configured to be {max}"),
    _ => (),
}
```

- we can write this:

```rust
let config_max = Some(3u8);
if let Some(max) = config_max {
    println!("The maximum is configured to be {max}");
}
```

- staying on happy path aka `let...else`:

```rust
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}
```

## 19. Pattern matching

### All the Places Patterns Can Be Used

- we can mix and match `if let`, `else if`, and `else if let` expressions
- for example:

```rust
fn main() {
    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    if let Some(color) = favorite_color {
        println!("Using your favorite color, {color}, as the background");
    } else if is_tuesday {
        println!("Tuesday is green day!");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the background color");
        } else {
            println!("Using orange as the background color");
        }
    } else {
        println!("Using blue as the background color");
    }
}
```

- `while let` is similar to `if let`:

```rust

let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for val in [1, 2, 3] {
            tx.send(val).unwrap();
        }
    });

    while let Ok(value) = rx.recv() {
        println!("{value}");
    }
```

### Refutability: Whether a Pattern Might Fail to Match

### Pattern Syntax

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

## 20. Advanced Features
