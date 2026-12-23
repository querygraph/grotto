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

## Test

```
cargo test --workspace
cargo test --workspace -- --ignored    # needs Docker, with the prover already in it
```

Apache-2.0.
