###### note: almost everything is exclussively in lowercase or uppercase because of the vibes i want the language to have: unserious, informal and friendly. also i won't take responsibility for the disgust, anger, frustration, or anything else you may feel reading this text :Þ

# seabun!

<p align="center">
    <img src="images/seabun_transparent.png" alt="seabun logo. a rounded sea bunny shape with a wave-like pattern in the middle of the face." width="450" height="450">
</p>

-----

## introduction

seabun (lowercase everything) is a somewhat silly programming language i'm making for fun :3

i'm designing it to be as low-level-but-also-readable as i can, and i'm planing to make it compile to c-compatible LLVM IR

### design philosophy

seabun aims to be _different_ (not better, not cool, just different), breaking some common practices for the sole purpose of diverging from "the norm" (and because i want to heheheh), so it's a very opinionated language (if you couldn't tell already lol).

some of these "strange" design choices include:

- main is an expression itself, it's not a function.
    - `main ...`
    - `main { ... }`
- using a period (.) instead of a semicolon (;)
- using `¬` instead of `!` for "not"
- making boolean operaions the "default", and base bit-wise operations' appearance on them
    - for example, unlike C and co.'s bitwise `&` and logical `&&`, you have bitwise `~&` and logical `&`
- making all functions be closures (like C's function pointers)
- using `: ...`, `: ... !` and `: ... ?` instead of `( ... )` when calling and defining functions
    - `let f = fun: x T, ... do ...`
    - `let f = fun: x T, ... { ... }`
    - `let f = fun: x T, ... -> T do ...`
    - `let f = fun: x T, ... -> T { ... }`
    - `f: x, ... !`
    - `f: x, ... ?`
    - `f: x, ...`
        - `!` can only be dropped when the call is by itself (not "nested"). that means `first: second!` is the same as `first: second!!`, as the `!` belongs to the inner call
        - for function declarations, `!` and nothing is the same. `?` tells the compiler a call may return an error<sup>(i'm still deciding which way to go with this)</sup>.
- using a similar syntax to functions for defining records (structs)
    - `rec: ...`
    - `rec: ... !`
- using `{{ ..., ... }}` for defining tuples
- using `<| ... |>` for defining enums
- giving default values to all primitive types (and therefore to all user-defined types)
- not being able to define methods for types (like class methods in OOP or `impl` statements in rust")

... and many more that can be seen in `ideas/seabun.cbun` and `ideas/random_ideas.cbun`

-----

## examples

###### ( i should finish the compiler first lol-)

#### absolutely nothing!!!!
```
main.
```

#### still absolutely nothing!!1!1!
```
main {}
```

#### hello world
```
main show "hello, world.\n".
```

#### hello world v2
```
main {
    let hello = "hello, ".
    let world = "world.\n".
    show hello, world.
}
```

#### add two numbers
```
main {
    let a = 1 + 2.
    show a as str, "\n".
}
```

