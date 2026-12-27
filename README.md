# grotto

What [rat](https://github.com/querygraph/rat), [Rox](https://github.com/querygraph/rox) and Vox share. Each piece is a folder that depends on none of the three.

## prover

The Rust crate `grotto-prover` gets [Rattle](https://github.com/anthropics/rattle)'s prover and starts it in Docker. It says which prover it is, downloads it, checks its SHA-256 before Docker sees it, and starts a container with no network and none of your folders. What a program then asks of the prover, and how it reads the answer, is its own.

```toml
[dependencies]
grotto-prover = { git = "https://github.com/querygraph/grotto", rev = "COMMIT" }
```

```rust
let setup = grotto_prover::Setup {
    container: format!("mine-{}", grotto_prover::told("id")),
    options: vec!["--cpus".into(), "4".into()],
    files: vec![],
    cache: "/home/me/.cache/mine".into(),
    site: None,
    fetch: &|from, to| my_download(from, to),
};
setup.start(|| ())?;
let said = grotto_prover::docker(&["exec", &setup.container, "true"], None)?;
```

If you keep answers from the prover, put `grotto_prover::fingerprint()` in their key. It changes whenever this crate's code or the prover does.

The prover is for x86-64 Linux, and Docker runs it elsewhere. That was tried on Linux and on an Intel Mac, not on Apple chips or Windows.

## verdicts

The Rust crate `grotto-verdicts` reads and writes `verdicts-1`, the form in which a tool tells other programs its verdict on each function. [COMMON.md](COMMON.md#verdicts-as-data) describes the form. A report that contradicts itself is refused whole, both when it is read and before it is written. The same verdicts are always the same bytes.

```toml
[dependencies]
grotto-verdicts = { git = "https://github.com/querygraph/grotto", rev = "COMMIT" }
```

```rust
use grotto_verdicts::{By, Verdicts};

let said = Verdicts::read(&text)?;
// The functions without a verdict, counted by what stopped them.
let waiting = said.waits(By::Cause);
// A tool makes its own report, and writes it only if a reader would accept it.
let mine = Verdicts::new("mine", "small 1.0.0", functions).checked()?.write();
```

`grotto_verdicts::rox_check::verdicts(&report, unit, folder)` gives what a report of `rox check --json` says, as `verdicts-1`. So whoever keeps such reports needs no conversion of their own. It was taken from Rox's code for `rox verdicts`, and a report from Rox's tests holds it to the same answers. `folder` is where the crate's root file is in its package, `src` for most: the report doesn't say that.

`grotto_verdicts::approved::compare(&text, tool, now, elsewhere)` says how each rule in a file of approved rules stands against the code: `approved`, `changed`, `gone` or `not checked`. [COMMON.md](COMMON.md#approvals-that-travel) describes that file. `approved::digest(&rule)` makes the digest that a person approves. A tool gives the two what it knows of its own code, so that no tool compares in a way of its own.

## editors

`editors/core` is a VS Code extension without its language: links above functions, the results view, cancelling, results that go stale, and approving rules. Rox and Vox each add a short adapter. It names no language and no tool, and a test checks that. `editors/core/test/toy` is the smallest whole adapter.

[COMMON.md](COMMON.md) says what Rox and Vox have in common, how an adapter is made, and how rules that a person approved travel with a project.

[MULTILINGUAL-ROX-RAT-DEN.md](MULTILINGUAL-ROX-RAT-DEN.md) is a design that isn't built yet: one extension for Rust, OxCaml and Blood, with rat and the den in it.

## Test

```
cargo test --workspace
cargo test --workspace -- --ignored    # needs Docker, with the prover already in it
cd editors && npm ci && npx tsc && node --test core/test/*.test.ts    # Node 22.18 or later
```

Apache-2.0.
