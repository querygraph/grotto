![A shaggy ox leaps over the Golden Gate, and a rat with a checked package rides a rattlesnake across a yellow moon. Below them is the open door of den.rattle.fast, full of packages. A robot, a man in a rattle.fast shirt and an alien look on.](headboard.png)

# Prove the code you already have

*Rox for Rust, Vox for OxCaml, rat and the den for Rattle, and one place to follow it all: [rattle.fast](https://rattle.fast/)*

Here is a function that finds the middle of a range of seats.

```rust
pub fn middle(low: u32, high: u32) -> u32 {
    low + (high - low) / 2
}
```

It compiles, and it's safe Rust. Ask Rox about it, and you learn something else:

```
$ rox check seat.rs
  ! middle  safe, may panic
      line 3: the subtraction may go below zero, when `high < low`
        low + (high - low) / 2
```

Nobody wrote a test or a proof for that, and nobody changed the file. Behind the answer is a real prover: [Rattle](https://github.com/anthropics/rattle), which Anthropic released on December 18 as a research preview.

Today we're announcing four tools and a website around it:

| | What it's for |
|---|---|
| **[Rox](https://github.com/querygraph/rox)** | Check the Rust you have, in VS Code or on the command line |
| **[Vox](https://github.com/querygraph/vox)** | The same for parallel OxCaml |
| **[rat](https://github.com/querygraph/rat)** | A package manager for Rattle |
| **[The den](https://den.rattle.fast/)** | Its registry, with Rattle packages and checked Rust crates |
| **[rattle.fast](https://rattle.fast/)** | A hub for Rattle, verified Rust and AnTT: books, news, research and the den |

All four tools are open source under Apache 2.0. They're independent projects, and not part of Anthropic's Rattle.

## Why now

Rattle is a language much like Rust in which a function can carry a contract, and the compiler checks a proof that the code keeps it. The proofs are written in AnTT, a proof assistant that comes with it. The Rattle project follows them down to the bytes of the x86-64 program.

That is a big step, and also a big ask. Most of us have Rust or OxCaml that works, and won't rewrite it in a new language to find out whether one function can panic. So we started from the other end: keep your language, your compiler and your files, and let the prover come to you.

## Rox: ordinary Rust, checked

Rox reads your `.rs` files, gives Rattle a private copy, and reports back in plain words. For each function, it says whether Rattle proved it safe, whether it can panic, and at which line and when.

If the answer is "only when somebody calls it wrongly", say so in a comment above the function. `rustc` ignores it, and Rox holds the code to it:

```rust
//@ panics only when high < low
//@ ensures result <= high
pub fn middle(low: u32, high: u32) -> u32 {
    low + (high - low) / 2
}
```

```
$ rox check seat.rs
  ✓ middle  safe, panics only when high < low
      proved: ensures result <= high
```

From then on, Rox checks each caller that it reads against that rule. In VS Code, click **Verify** above a function to check what's on your screen, saved or not. Once you've read a rule, you can approve it. If anyone changes the rule later, Rox tells you, even when the new proof passes.

Rox works on whole Cargo projects too, with the crates that they use. What Rattle can't read yet, Rox sets aside, and it says so in the answer: *safe if those set aside are*.

**[Get Rox 0.2.0](https://github.com/querygraph/rox/releases/latest)** · **[Read The Rox Guide](https://firstpair.org/read/rox/)**

## Vox: the same idea for OxCaml

This way of working began with Vox, for OxCaml: Jane Street's OCaml with types for safe parallel code. Here is the same function there:

```ocaml
let middle low high = low + (high - low) / 2
```

```
$ vox check seat.ml
seat.ml:1:29: V110 middle with low = 1, high = min_int fails because min_int - 1 wraps to max_int.
```

Vox looked for a proof, and found two numbers that break it. Now say what the function accepts and what it promises. Both rules are ordinary functions that you can call and test:

```ocaml
let ordered low high = 0 <= low && low <= high
let between (low : int) high m = low <= m && m <= high

let middle low high = low + (high - low) / 2
[@@vox.requires ordered] [@@vox.ensures between]
```

```
Both AnTT kernels checked 3 claims without axioms.
middle requires ordered ensures between
```

That covers every pair of numbers that `ordered` lets in, and Vox checks each caller in the file against it. The compiler ignores the rules, and you ship the native code that you had before.

Vox goes further for parallel code. It comes with Aurox, a library whose parallel loops give the answer of the plain one, and with exercises to edit. In one of them, a search has to hide even the fact that a secret document matched.

Both tools have **Verify** above each function in VS Code, and both tell you when a rule that you approved has changed.

**[Get Vox 0.7.2](https://querygraph.github.io/vox/)** · **[Watch the setup](https://youtu.be/Qob4Z0yWqVM)**, recorded with 0.7.1 · **[Read The Vox Guide](https://firstpair.org/read/vox/)**

## rat: packages with contracts

If you do want to write Rattle itself, start with rat. It creates a project, fetches a pinned prover, and builds, tests and proves your code in a container without a network. So it works on an Intel Mac as well as on Linux.

```
rat new hello --bin && cd hello
rat run
rat add zlib
rat prove
```

The last command proves your program and the ten packages of zlib together, in the exact versions that your lock file names. You don't have to take the publisher's word for it.

rat takes the idea of a contract into versions. When you publish, it compares what your package requires and promises with the last release, and refuses a version number that is too small for the change. A package that does IO, calls foreign code, assumes an axiom or skips a proof has to be let in by name, however deep in the tree it is.

**[Get rat 0.2.0](https://github.com/querygraph/rat/releases/tag/v0.2.0)**, an early preview · **[Read The Rat Guide](https://firstpair.org/read/rat/)**

## The den: what's proved, and what isn't

A Rattle package is called a *scute*, after the plates of a snake's armor. The first ones in the den are Rattle's verified zlib, repackaged in ten parts. Whatever its compressor writes, its decompressor is proved to turn back into the same bytes.

Beside them are 252 Rust crates. Of 229, the den has the author's own archive, byte for byte. The other 23 are copies that Rox changed so that Rattle can read more of them, and each lists its changes. Rattle proved 192 of the 252 free of undefined behavior on Linux. Another 57 aren't fully proved, and 3 have no code there to prove. They are marked as such, because that is worth knowing as well.

You can publish there too: log in at [publish.rattle.fast](https://publish.rattle.fast/) with GitHub or Google, make a token, and run `rat login` and `rat publish`. We prove each package again and read it before it goes in.

You don't need to leave Cargo to use them. Run `rat cargo` in an ordinary Rust project. It looks up the exact versions in your `Cargo.lock`, says what is proved about each one that the den has, and puts in the changed copy where there is one. If a crate has unsafe code, its proof counts only with the build settings described below, and `rat cargo` names those crates.

The den's list is signed, and a published release never changes. Your lock file remembers the last list you saw, so the den can't quietly go back or rewrite its history.

**[Look around the den](https://den.rattle.fast/)**

## rattle.fast: where to start and what's new

[rattle.fast](https://rattle.fast/) is an independent guide to Rattle, verified Rust and AnTT. It has:

- **Books**, all free to read online, or as PDF and EPUB. *The Rattle Guide* is Anthropic's own. *Rattle Eats Rust* follows a café's order counter from Rust to Rattle, and *AnTT Eats Lean* teaches proofs by hand through a courier who follows a verified route and ends up in the park. Four more show AnTT and Lean at work, from the Talmud to AI agents that overspend.
- **[News](https://rattle.fast/news)**, every day, from Rattle's neighbors as well: Lean, Mathlib, Verus, Kani, Dafny, F\* and others.
- **Research**: a [comparison of Verus, Anneal and Rattle](https://rattle.fast/rust-provers), and a [review of two audits of Rattle](https://rattle.fast/audits) against its source.
- **The den**, and how to build Rattle yourself.

## What a proof here doesn't tell you

A tool that says "proved" owes you the rest of the sentence.

- **Rattle is a research preview.** Anthropic says that it hasn't been audited for security and isn't maintained, and its threat model lists known holes. Don't rely on it alone for code that matters.
- **Rox's proofs are about Rattle's build of your code**, not `rustc`'s. For unsafe code and for some rules, they hold only if you build with overflow checks and debug assertions on, and with `panic = "abort"`. Rox says when that matters. Cargo's usual profiles differ.
- **"Safe" isn't "correct".** Without a rule, Rox tells you about undefined behavior and panics. Whether the function does what you wanted is for a rule to say, and for you to read.
- **Much of Rust is still out of reach.** Rattle has no procedural macros and can't read many popular crates. In a real project, expect many answers that start with "safe if", and some functions with no answer.
- **Vox's proofs are about your OCaml source.** They rely on Vox to translate it to AnTT, and on the OxCaml compiler to turn it into machine code. Vox also covers only a part of the language, and refuses the rest by name.
- **Rattle proves everything for x86-64 Linux.** On a Mac, the prover runs in Docker, for Vox as well. Rox and rat haven't been tried on Apple chips yet.

## Try it

**If you write Rust,** install [the Rox extension](https://github.com/querygraph/rox/releases/latest) for VS Code, run **Rox: Check Setup** and click **Verify** above a function. You need Docker, and the first setup downloads 158 MB. For the command alone:

```
cargo install --git https://github.com/querygraph/rox --tag v0.2.0 rox
rox setup
```

**If you write OxCaml,** [get Vox](https://querygraph.github.io/vox/) and open its volume example. Change one number, and see what it tells you.

**If you want to write Rattle,** install rat and make a project:

```
cargo install --git https://github.com/querygraph/rat --tag v0.2.0
rat new hello --bin
```

**If you'd rather read first,** start at [rattle.fast](https://rattle.fast/).

Then tell us which function surprised you, and which crate you'd like to see in the den: [Rox](https://github.com/querygraph/rox/issues), [Vox](https://github.com/querygraph/vox/issues), [rat](https://github.com/querygraph/rat/issues).
