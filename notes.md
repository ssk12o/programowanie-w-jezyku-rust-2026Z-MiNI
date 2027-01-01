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
    - [Defining and Instantiating Structs](#defining-and-instantiating-structs)
    - [An Example Program Using Structs](#an-example-program-using-structs)
    - [Methods](#methods)
  - [6. Enums](#6-enums)
    - [Defining an Enum](#defining-an-enum)
    - [The match Control Flow Construct](#the-match-control-flow-construct)
    - [Concise Control Flow with if let and let...else](#concise-control-flow-with-if-let-and-letelse)
  - [19. Pattern matching](#19-pattern-matching)
    - [All the Places Patterns Can Be Used](#all-the-places-patterns-can-be-used)
    - [Refutability: Whether a Pattern Might Fail to Match](#refutability-whether-a-pattern-might-fail-to-match)
    - [Pattern Syntax](#pattern-syntax)
  - [8. Common Collections](#8-common-collections)
    - [Storing Lists of Values with Vectors](#storing-lists-of-values-with-vectors)
    - [Storing UTF-8 Encoded Text with Strings](#storing-utf-8-encoded-text-with-strings)
    - [Storing Keys with Associated Values in Hash Maps](#storing-keys-with-associated-values-in-hash-maps)
  - [9. Error Handling](#9-error-handling)
    - [Unrecoverable Errors with panic](#unrecoverable-errors-with-panic)
    - [Recoverable Errors with Result](#recoverable-errors-with-result)
  - [10. Generic types, traits, and Lifetimes](#10-generic-types-traits-and-lifetimes)
  - [7. Packages, Crates and Modules](#7-packages-crates-and-modules)
  - [11. Writing Automated Test](#11-writing-automated-test)
  - [13. Functional Language Features](#13-functional-language-features)
  - [14. More about Cargo and Crates.oi](#14-more-about-cargo-and-cratesoi)
  - [15. Smart Pointers](#15-smart-pointers)
  - [16. Fearless Concurrency](#16-fearless-concurrency)
  - [17. Fundamentals of Async](#17-fundamentals-of-async)
  - [18. OOP](#18-oop)
  - [20. Advanced Features](#20-advanced-features)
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

- `for` can be used to restructure structures:

```rust
  let v = vec!['a', 'b', 'c'];

    for (index, value) in v.iter().enumerate() {
        println!("{value} is at index {index}");
    }
```

- function parameters also can be used:

```rust
fn print_coordinates(&(x, y): &(i32, i32)) {} 
```

### Refutability: Whether a Pattern Might Fail to Match

- patterns can be `refutable` and `irrefutable`

- `irrefutable` are the patterns that will anything, eq: `let x = 5`

- `refutable` are patterns that can fail to match:
  - `if let Some(x) = a_value`
  - `if let &[x, ..] = a_slice`

### Pattern Syntax

- shadowing:

```rust
let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(y) => println!("Matched, y = {y}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");
```

- matching multiple patterns using `|`:

```rust
    let x = 1;

    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }
```

- matching ranges with `..=`:

```rust
    let x = 5;

    match x {
        1..=5 => println!("one through five"),
        _ => println!("something else"),
    }
```

or:

```rust
    let x = 'c';

    match x {
        'a'..='j' => println!("early ASCII letter"),
        'k'..='z' => println!("late ASCII letter"),
        _ => println!("something else"),
    }
```

- deconstructing `struct`s:

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x: a, y: b } = p;
}
```

- to not have to `let Point { x: x, y: y } = p;` we can:

```rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 0, y: 7 };

    let Point { x, y } = p;
}
```

- and we can decontruct with filtering:

```rust
    let p = Point { x: 0, y: 7 };

    match p {
        Point { x, y: 0 } => println!("On the x axis at {x}"),
        Point { x: 0, y } => println!("On the y axis at {y}"),
        Point { x, y } => {println!("On neither axis: ({x}, {y})");}
    }
```

- decontructing `enum`s:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

match msg {
    Message::Quit => 
        println!("The Quit variant has no data to destructure.");
    Message::Move { x, y } => 
        println!("Move in the x direction {x} and in the y direction {y}");
    Message::Write(text) => 
        println!("Text message: {text}");
    Message::ChangeColor(r, g, b) => 
        println!("Change color to red {r}, green {g}, and blue {b}");
}
```

- patterns can be nested ex: `enum` in `enum`

```rust
enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(Color),
}

fn main() {
    let msg = Message::ChangeColor(Color::Hsv(0, 160, 255));

    match msg {
        Message::ChangeColor(Color::Rgb(r, g, b)) => {
            println!("Change color to red {r}, green {g}, and blue {b}");
        }
        Message::ChangeColor(Color::Hsv(h, s, v)) => {
            println!("Change color to hue {h}, saturation {s}, value {v}");
        }
        _ => (),
    }
}
```

- and it can be even quite complicated
`let ((feet, inches), Point { x, y }) = ((3, 10), Point { x: 3, y: -10 });`

- we can ignore some parameters using `_` and ignore rest using `..`
  - ```rust fn foo(_: i32, y: i32)```

  - ```rust
    match (setting_value, new_setting_value) {
        (Some(_), Some(_)) => {
            println!("Can't overwrite an existing customized value");
        }
        _ => {
            setting_value = new_setting_value;
        }
    }
    ```

  - ```rust

    struct Point {
        x: i32,
        y: i32,
        z: i32,
    }
    let origin = Point { x: 0, y: 0, z: 0 };
    match origin {
        Point { x, .. } => println!("x is {x}"),
    }
    ```

  - or even

   ```rust
    let numbers = (2, 4, 8, 16, 32);

    match numbers {
        (first, .., last) => {}
   ```

- to silence compiler about unused variable write `_var`:

```rust
fn main() {
    let _x = 5; // no error
    let y = 10; // error if not used
}
```

yet it is important to notice difference between

```rust
    if let Some(_s) = s { //consumes s
    if let Some(_) = s { //doesn't consume s
```

- `match guard`s allow adding additional conditions to match:

```rust
match num {
    Some(x) if x % 2 == 0 => println!("The number {x} is even"),
    Some(x) => println!("The number {x} is odd"),
    None => (),
}
```

- `match guard`s can be used to solve shadowing problem:

```rust
let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(n) if n == y => println!("Matched, n = {n}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");

```

- here `match` applies to all the number:

```rust
match x {
    4 | 5 | 6 if y => println!("yes"),
    _ => println!("no"),
}
```

- it behaves this way `(4 | 5 | 6) if y => ...` rather than that `4 | 5 | (6 if y) => ...`

- the at `@` operator binding lets us create a variable that holds a value at the same time we’re testing that value for a pattern match.

```rust
enum Message {
    Hello { id: i32 },
}

let msg = Message::Hello { id: 5 };

match msg {
    Message::Hello { id: id @ 3..=7 } => {
        println!("Found an id in range: {id}")
    }
    Message::Hello { id: 10..=12 } => {
        println!("Found an id in another range")
    }
    Message::Hello { id } => println!("Found some other id: {id}"),
}
```

## 8. Common Collections

### Storing Lists of Values with Vectors

- there are a few ways to access element of vector

```rust
    let v = vec![1, 2, 3, 4, 5];

    let does_not_exist = &v[100]; // panics in debug, poroblem in prod
    let does_not_exist = v.get(100); // none
```

- ```rust
    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
    }
  ```

- when the vector gets dropped, all of its contents are also dropped

### Storing UTF-8 Encoded Text with Strings

- String types are: `str`, borrowed: `&str` and stdlib `String`
- `.to_string()` method converts literal to string
- `String::from()` constructor also works
- `push_str()`
- `push()`
- `format!()`
- indexing dosent work with strings becaouse of UTF-8

- iterating over `string`s:
  - `.chars()`
  - `.bytes()`

### Storing Keys with Associated Values in Hash Maps

- `Hash Maps` in rust aka
hash, map, object, hash table, dictionary, or associative array.
- located in `use std::collections::HashMap;`
- create using `HashMap::new()`
- add value by `map.insert(key, val)`
- receive by:

```rust
    let score = map.get(&key).copied().unwrap_or(0);
```

- we can iterate throughout all of map values:

```rust
  use std::collections::HashMap;

let mut scores = HashMap::new();

scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Yellow"), 50);

for (key, value) in &scores {
    println!("{key}: {value}");
}
```

- without references of non-`copy` elements, hash maps take ownership:

```rust
let field_name = String::from("Favorite color");
let field_value = String::from("Blue");

let mut map = HashMap::new();
map.insert(field_name, field_value); // both field_* are invalid
```

- `insert()` overwrites key-value if it already exists
- `entry()` -> `Entry` enum
- `or_insert()`  method on `Entry` is defined to return a mutable reference to the value for the corresponding Entry key if that key exists, and if not, it inserts the parameter as the new value for this key and returns a mutable reference to the new value.

```rust
    scores.entry(String::from("Blue")).or_insert(50);
```

- we can do it other way round

```rust
let count = map.entry(word).or_insert(0);
*count += 1;
```

## 9. Error Handling

- `Result<T, E>` for recoverable errors, `panic!` for rest

### Unrecoverable Errors with panic

- to abort instead of unwinding (aka to offload cleaning shit to os)

```toml
[profile.release]
panic = 'abort'
```

- `panic!("msg)`

### Recoverable Errors with Result

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `.unwrap()` returns inside of `Ok()` of `panic!()`s
- `expect!("message)` also contains message
- instead of manually propagating errors we can use `?` operator:

```rust
use std::fs::File;
use std::io::{self, Read};

fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}
```

- Error values that have the ? operator called on them go through the from function, defined in the From trait in the standard library, which is used to convert values from one type into another. When the ? operator calls the from function, the error type received is converted into the error type defined in the return type of the current function. This is useful when a function returns one error type to represent all the ways a function might fail, even if parts might fail for many different reasons.

- we are only allowed to use the `?` operator in a function that returns `Result`, `Option`, or another type that implements `FromResidual`.

- `?` allows `Result` -> `Result` and `Option` -> `Option` but not mix

- main that allows all kinds of errors:

```rust
fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;

    Ok(())
}
```

### To panic! or Not to panic

- common sense (be honest)

## 10. Generic types, traits, and Lifetimes

### Generic Data Types

- to **generalize** function

```rust
fn largest<T>(list: &[T]) -> &T {
```

- same with `struct`s:

```rust
struct Point<T> {
    x: T,
    y: T,
}
```

- and for methods:

```rust
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}
```

- but we can also implement it just for concrete type:

```rust
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
```

- and that means that we can mixup:

```rust
impl<X1, Y1> Point<X1, Y1> {
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
        Point { ... }
    }
}
```

- but rust is meh here as we cannot specialize, eg implement for all the types
`T` and for concrete specialization of subtype `T`-like

### Defining Shared Behavior with Traits

- `trait` is ~interface
- def `trait` as:

```rust
pub trait Summary {
    fn summarize(&self) -> String;
}
```

- implement `trait` as:

```rust
impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}
```

- Other crates that depend on the aggregator crate can also bring the Summary trait into scope to implement Summary on their own types. One restriction to note is that we can implement a trait on a type only if either the trait or the type, or both, are local to our crate. For example, we can implement standard library traits like Display on a custom type like SocialPost as part of our aggregator crate functionality because the type SocialPost is local to our aggregator crate. We can also implement Summary on Vec<T> in our aggregator crate because the trait Summary is local to our aggregator crate.

But we can’t implement external traits on external types. For example, we can’t implement the Display trait on Vec<T> within our aggregator crate, because Display and Vec<T> are both defined in the standard library and aren’t local to our aggregator crate. This restriction is part of a property called coherence, and more specifically the orphan rule, so named because the parent type is not present. This rule ensures that other people’s code can’t break your code and vice versa. Without the rule, two crates could implement the same trait for the same type, and Rust wouldn’t know which implementation to use.

- we can define default implementations that can be then overwritten:

```rust
pub trait Summary {
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}
```

- it isn’t possible to call the default implementation from an overriding implementation of that same method.

- require in func:

```rust
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}
```

- or longer:

```rust
pub fn notify<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}
```

- notice difference between
  - `pub fn notify(item1: &impl Summary, item2: &impl Summary) {`
  - `pub fn notify<T: Summary>(item1: &T, item2: &T) {`

- to require multiple traits:
  - `pub fn notify(item: &(impl Summary + Display)) {`
  - `pub fn notify<T: Summary + Display>(item: &T) {`

- alternativley we can use `where`:

```rust
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
```

- to return type that implements trait: `fn returns_summarizable() -> impl Summary {`

- thou this code is invalid...

```rust
fn returns_summarizable(switch: bool) -> impl Summary {
    if switch {
        NewsArticle {
            headline: String::from(
                "Penguins win the Stanley Cup Championship!",
            ),
            location: String::from("Pittsburgh, PA, USA"),
            author: String::from("Iceburgh"),
            content: String::from(
                "The Pittsburgh Penguins once again are the best \
                 hockey team in the NHL.",
            ),
        }
    } else {
        SocialPost {
            username: String::from("horse_ebooks"),
            content: String::from(
                "of course, as you probably already know, people",
            ),
            reply: false,
            repost: false,
        }
    }
}
```

-

```rust
use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}
```

- blanket implementatioons:

```rust
impl<T: Display> ToString for T {
    // --snip--
}

```

### Validating references with Lifetimes

- syntax:

```rust
    &i32        // a reference
    &'a i32     // a reference with an explicit lifetime
    &'a mut i32 // a mutable reference with an explicit lifetime
```

- lifetimes are generics:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

- in structs:

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
```

- Ellision rules:
  - The first rule is that the compiler assigns a different lifetime parameter to each lifetime in each input type. References like `&'_i32` need a lifetime parameter, and structures like `ImportantExcerpt<'_>` need a lifetime parameter. For example:
    - The function `fn foo(x: &i32)` would get one lifetime parameter and become `fn foo<'a>(x: &'a i32)`.
    - The function `fn foo(x: &i32, y: &i32)` would get two lifetime parameters and become `fn foo<'a, 'b>(x: &'a i32, y: &'b i32)`.
    - The function `fn foo(x: &ImportantExcerpt)` would get two lifetime parameters and become `fn foo<'a, 'b>(x: &'a ImportantExcerpt<'b>)`.

  - The second rule is that, if there is exactly one input lifetime parameter, that lifetime is assigned to all output lifetime parameters: `fn foo<'a>(x: &'a i32) -> &'a i32`

  - The third rule is that, if there are multiple input lifetime parameters, but one of them is `&self` or `&mut self` because this is a method, the lifetime of self is assigned to all output lifetime parameters. This third rule makes methods much nicer to read and write because fewer symbols are necessary.

- Lifetime names for struct fields always need to be declared after the impl keyword and then used after the struct’s name because those lifetimes are part of the struct’s type.

```rust
    impl<'a> ImportantExcerpt<'a> {
```

- `'static` lifetine can live for the entire duration of the program, eq:

```rust
    let s: &'static str = "I have a static lifetime.";
```

- to show all:

```rust
use std::fmt::Display;

fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}
```

## 7. Packages, Crates and Modules

- A package can contain multiple binary crates and optionally one library crate.

- structure:
  - Packages: A Cargo feature that lets you build, test, and share crates
  - Crates: A tree of modules that produces a library or executable
  - Modules and use: Let you control the organization, scope, and privacy of paths
  - Paths: A way of naming an item, such as a struct, function, or module

### Packages and crates

- A crate is the smallest amount of code that the Rust compiler considers at a time.

- A package is a bundle of one or more crates that provides a set of functionality. A package contains a Cargo.toml file that describes how to build those crates.

### Control scope and privacy with modules

- Just read stuff [here.](https://rust-book.cs.brown.edu/ch07-02-defining-modules-to-control-scope-and-privacy.html#modules-cheat-sheet)

### Paths for Referring to an Item in the Module Tree

- A path can take two forms:
  - An absolute path is the full path starting from a crate root; for code from an external crate, the absolute path begins with the crate name, and for code from the current crate, it starts with the literal crate.
  - A relative path starts from the current module and uses self, super, or an identifier in the current module.

- `pub` to make stuff public

- Items in a parent module can’t use the private items inside child modules, but items in child modules can use the items in their ancestor modules.

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}
pub fn eat_at_restaurant() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();

    // Relative path
    front_of_house::hosting::add_to_waitlist();
}
```

- [important reading considering designing rust api](https://rust-lang.github.io/api-guidelines/)
- `super` is like `../`
- `crate` is like `/`
- `use` is like `ln -s * *`

- `pub enum` oznacza że wszystkie warianty są publiczne
- `pub struct` oznacza, że struktura jest publiczna -- ale jej pola już nie. Je trzeba osobno dodać.

- `use` to import to shorthand names:

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

- For functions export to its module, for structs and enum till them

- re-exporting -- bringing an item into scope but also making that item available for others to bring into their scope.

```rust
mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}
pub use crate::front_of_house::hosting;
pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

- decluttering:

```rust
use std::cmp::Ordering;
use std::io;
// ->
use std::{cmp::Ordering, io};
```

- glob operator

```rust
use std::collections::*;
```

### Separating modules into different files

Filename: `src/lib.rs`

```rust
mod front_of_house;

pub use crate::front_of_house::hosting;

pub fn eat_at_restaurant() {
    hosting::add_to_waitlist();
}
```

Filename: `src/front_of_house.rs`

```rust
pub mod hosting;
```

Filename: `src/front_of_house/hosting.rs`

```rust
pub fn add_to_waitlist() {}
```

## 11. Writing Automated Test

## 13. Functional Language Features

### Closures

- syntax:

```rust
fn  add_one_v1   (x: u32) -> u32 { x + 1 }
let add_one_v2 = |x: u32| -> u32 { x + 1 };
let add_one_v3 = |x|             { x + 1 };
let add_one_v4 = |x|               x + 1  ;
```

- `let f = |_| (); // sometimes called the "toilet closure"`

- Closures can capture values from their environment in three ways: borrowing immutably, borrowing mutably, and taking ownership.

- closures are also subjects to borrow checker

```rust
fn main() {
    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let mut borrows_mutably = || list.push(7);

    // not possible. Borrow checker screams here!
    // println!("After calling closure: {list:?}");
    borrows_mutably();
    println!("After calling closure: {list:?}");
}
```

- `move` keyword to force taking ownership

```rust
    let list = vec![1, 2, 3];
    thread::spawn(move || println!("From thread: {list:?}")).join().unwrap();
```

- A closure body can do any of the following:
  - move a captured value out of the closure
  - mutate the captured value
  - neither move nor mutate the value
  - capture nothing from the environment to begin with.

- closures can implement this traits:
  - `FnOnce` applies to closures that can be called once. All closures implement at least this trait because all closures can be called. A closure that moves captured values out of its body will only implement FnOnce and none of the other Fn traits because it can only be called once.

  ```rust
  impl<T> Option<T> {
    pub fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T
    {
        match self {
            Some(x) => x,
            None => f(),
        }
    }

}
    ```

- `FnMut` applies to closures that don’t move captured values out of their body but might mutate the captured values. These closures can be called more than once.

    ```rust
    struct Rectangle { width: u32,
        height: u32,
    }

    fn main() {
        let mut list = [
            Rectangle { width: 10, height: 1 },
            Rectangle { width: 3, height: 5 },
            Rectangle { width: 7, height: 12 },
        ];

        list.sort_by_key(|r| r.width);
        println!("{list:#?}");
    }
    ```

- `Fn` applies to closures that don’t move captured values out of their body and don’t mutate captured values, as well as closures that capture nothing from their environment. These closures can be called more than once without mutating their environment, which is important in cases such as calling a closure multiple times concurrently.

### Processing a series of items with iterators

- In Rust, iterators are lazy --  no effect until you call methods that consume the iterator to use it up

- tierator must implement:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // methods with default implementations elided
}
```

- type `Item` and `Self::Item` which are defining an associated type with this trait. It says implementing the Iterator trait requires that you also define an Item type, and this Item type is used in the return type of the next method. In other words, the Item type will be the type returned from the iterator.

- iterators must be `mut` to be used.

- iterators `.iter()` out of the box return immutable references to valuse.

- `.into_iter` to take responsibility of vals

- `.iter_mut()` to get mutable references

- Methods that call next are called consuming adapters

- Iterator adapters produce different iterators by changing some aspect of the original iterator.

- calling the iterator adapter method map, which takes a closure to call on each item as the items are iterated through. The map method returns a new iterator that produces the modified items

```rust
    let v1: Vec<i32> = vec![1, 2, 3];

    v1.iter().map(|x| x + 1);
```

- `collect` method consumes the iterator and collects the resultant values into a collection data type.

```rust
    let v1: Vec<i32> = vec![1, 2, 3];

    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect();

    assert_eq!(v2, vec![2, 3, 4]);
```

- filtering with closure

```rust
fn shoes_in_size(shoes: Vec<Shoe>, shoe_size: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == shoe_size).collect()
}
```

## 14. More about Cargo and Crates.oi

## 15. Smart Pointers

## 16. Fearless Concurrency

## 17. Fundamentals of Async

## 18. OOP

## 20. Advanced Features
