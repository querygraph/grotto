# One editor, one rat, one den, several languages

**Status: a design.** Nothing here is built unless it says so. It was written on 2026-12-26 by the session that works on Rox, from the code as it was that day. The session that works on Vox and the one that keeps rat and the den corrected it the same day, and what the page says about Vox, rat and the den comes from them. Where something isn't settled, the page says so. Alexy took the decisions at the end on that day and the next. The yes to anything that changes rat or the den, or that gets published, stays Alexy's.

rat and the den hold two languages now, Rattle and Blood. This page says how the editor can follow: one VS Code extension for Rust, OxCaml and Blood, with rat and the den in it. It also says what it takes for the den to hold OCaml packages that opam installs, and how much of what Rox does for Rust Blood can have.

[COMMON.md](COMMON.md) is the base. Its promises, its five verdicts and its formats hold for every language here.

## The answer in short

1. **One extension: yes.** `editors/core` has no language in it, and Rox and Vox are each a short adapter on it. Three adapters in one extension is a matter of packaging. It takes four small changes to the core and one new folder that holds pins.
2. **What everything shares is a piece of data.** A tool tells the editor, a build and the den what it found in one form, `verdicts-1`. Then the den's page, the editor and CI can't say three things about one function.
3. **The den comes into the editor through rat, and only through rat.** The editor runs `rat` and shows what it says. rat stays the only program that reads the den's signature.
4. **Blood gets what Rox has around its prover, and none of the proving.** Blood's compiler says which checks it proved. A small program, code-named Box, puts that in the shared form. Box proves nothing.
5. **OCaml packages fit the den as it is, and the shelf starts small.** opam reads a repository of plain files, so the den can write one, and nobody needs a new client. The den gives opam only what opam's and OxCaml's repositories don't have: a package that is first published in the den, and a changed copy, whose version says `+vox`. For any other package it keeps the report, and rat tells a project what the den knows about the bytes that it installed. Vox reads a part of OCaml today, so the first packages are Aurox and one small library.

## Where each language stands

| | Rust | OxCaml | Blood | Rattle |
|---|---|---|---|---|
| Tool | `rox` | `vox` | `blood`, which is Anomaly's | `rat prove` |
| What proves | Rattle | AnTT, replayed by two kernels | Blood's compiler | Rattle |
| What it proves | safe, never panics, and the function's rules | that the function ends, raises nothing and overflows nowhere, and its rules | single overflow and bounds checks | every contract of the package |
| What stays open | listed for each function | listed for each function | left to run time, with the contracts and the tests | nothing on den.rattle.fast, except the axioms and the foreign code that a package was granted |
| In the editor | Rox, on the core | Vox, on the core | Anomaly's highlighting. `blood lsp` exists, and their extension doesn't start it. | nothing yet |
| In the den | crates and roxies, as a Cargo registry | not yet | drops, each a Git repository | scutes |
| Installed by | Cargo | opam | `blood pkg add` | rat |
| Verdicts as data | `rox-check-1`, and `verdicts-1` from `rox verdicts`, which isn't released yet | `verdicts-1`, from Vox 0.8.0, which is being prepared | `blood profile --prove --json` | `rat prove --json`, without places |

Rattle is in the table because the den's first language has no editor. An adapter over `rat prove` is the natural fourth. This page doesn't design it.

## What all of them share

These are the ideas that come back in every language. Where an idea is shared as data, each tool tests what it writes against the cases in `editors/core/test/cases`.

| Idea | Shared as | What each language adds |
|---|---|---|
| The function list | a type in the core | how to find the functions |
| The snapshot: the exact bytes that a claim is about | code in the core | which files belong to a function |
| One of five verdicts for each function | `verdicts-1` | what was asked, in words that never change |
| A rule that a person approved | `approved-rules-1` | what a rule is, and its digest |
| What is outside the claim | `given` and `why` in the data, rows in the view | the list |
| An input that breaks the code | `refuted`, with the input | a way to find one |
| What a verdict was reached with | a second document beside `verdicts-1`, to be designed | the tool's version, its prover by hash, the compiler, the options, and the hash of each file |
| A report on a release | both documents, kept by the den word for word | the checks that need a compiler |
| A lock that is held against a signed list | rat | which lock a project has |
| A changed copy, with a reason for each change | the den's record | what may be changed |
| Proving again later | the den's record, which only grows | the prover |

The first six are in COMMON.md today. Vox proposed the seventh as a document of its own, because it is the same for a whole run. Rox's `rox-check-1` has most of it today: the hash of the program, the features, the target, the hash of each file, and each crate that was used, with its version and checksum. It doesn't name the prover. The last four are the den's, and the editor gets them from rat.

## One extension

### What it is made of

```
editors/core      the editor, with no language and no tool in it (as now)
editors/rat       the den in the editor: it names rat, and no language (new)
editors/vscode    the extension: pins, a manifest and its tests, and no logic (new)
```

- **The core stays as it is.** It names no language and no tool, and a test checks that.
- **Each adapter stays beside its tool.** Rox's is in Rox's repository and Vox's in Vox's. A tool and the code that reads its report change in one commit, and each has one owner. What only one tool has stays there too.
- **`editors/vscode` holds pins.** For each tool: the commit of its adapter with the hash of each file, and the version of its program with a hash for each platform. rat's program would be pinned the same way, once its releases have built programs. The build gets them, checks every hash, compiles and makes one VSIX for each platform. It needs no Rust and no OCaml.
- **A pin moves by pull request.** Whoever works on a tool proposes its new pin. The build refuses an adapter that was tested with other core files than the ones beside it. The hashes that each tool keeps of the core say which those were.
- **Tests stay where the prover is.** A tool's tests in a real VS Code need its prover, and stay in its repository. The build of the one extension runs a smaller test for each tool, which that tool's owner writes.
- **It has a version of its own.** Each release lists what is in it: the core's commit, each adapter's commit, and each program's version and hash. A verdict in the editor can then still name what proved it.

Rox and Vox each keep a copy of the core today. This turns that around for the one extension, and their own builds can stay for development.

### Why one, and not three

- A new language costs an adapter. It doesn't cost another copy of the packaging, the tests in a real VS Code, and a download page.
- A fix to the core reaches every language with one release.
- The den's part exists once. With three extensions it would be three views of one den, or a fourth extension.
- A project with two languages has one view of its packages. TypeSec has Rust and OxCaml, and the Brattle book has Blood and Rattle side by side.
- One download, and one yes for a release.

### What speaks against it, and the answer

- **Size.** Rox's VSIX is 2 MB. Vox's is about 45 MB from 0.8.0, because it works with no network once it's installed: 32 MB is the image of AnTT and 12 MB is `vox`. Rox and Vox proposed the programs without the image, which **Check Setup** would fetch. Alexy decided for everything in the download: the programs and the image, about 49 MB. OxCaml then works with no network once it's installed, and Vox's own extension isn't needed beside it. There is one image, for Linux on x64. On an Apple chip it runs under emulation, and nobody has tried Vox 0.8.0 there. Rattle's prover, 158 MB, is still fetched at **Check Setup**, after a question.
- **One release for all.** A tool that isn't ready keeps its old pin. Nobody waits for anybody, and no tool's own release waits for the one extension.
- **One adapter breaks.** Each is installed apart. One that fails to start says so in its own output, and the others work. A test starts the extension with an adapter that throws.
- **A platform without a program.** Rox and Vox have programs for macOS on both chips and for Linux on x64. Anywhere else a tool says so, and the rest works.
- **Approvals don't move by themselves.** VS Code keeps them for one extension, by its id, and the editor trusts no other. The core can export them and can't take them in. Under a new id everybody starts with none. The one extension keeps Rox's id, so only those who come from Vox's do. So the core gets a way to take approvals from an exported file. It is the fourth change below.
- **A tool's own extension beside the one.** Both would give the same commands and the same view, so only one can serve a tool. The one extension says so when it starts, and names what to remove.
- **Blood moves fast and isn't ours.** Box knows the versions of Blood that it was tried with. With another it gives `unknown` and says why. It never guesses at a changed output.
- **Whose name is on it.** Rox's. See the decisions.

Two other ways were looked at:

- **A host, and an extension for each language that registers with it while VS Code runs.** VS Code's own testing tools work so, and each language could ship alone. But then a host and an adapter meet on a person's machine that nobody tested together. rat's design avoids exactly that: one set of versions that are known to work together, and no plugin. The core's contract also still changes with each new idea.
- **VS Code's Testing view, with a proof as a test.** It knows passed, failed, skipped and errored. It has no place for `partial` or `open`, so "not proved" would show as failed. COMMON.md's fifth promise forbids that.

### What changes in the core

1. `manifest` takes several tools and gives one `package.json`, with each tool's commands, settings and view under its own prefix.
2. The entry point installs each adapter apart, and gives each a folder of its own for its work, its program and its example.
3. A tool's settings are taken by its whole prefix. Today the core takes every setting of the extension and cuts off as many letters as the tool's id has. With two tools in one manifest, each would get the other's settings.
4. The editor can take approvals from an exported file. It shows each rule and asks, because an approval is still what its user said yes to.

The rest is keyed by the adapter's id already: commands, approvals, the view, the problems and the status line.

### What a person sees

- **Commands keep the tool's name:** `Rox: Verify Function`, `Vox: Verify Function`, `Box: Verify Function`. Each shows only in a file of its language. The name stays because a claim names what proved it, and because guides, videos and key bindings use these names.
- **One results view for each tool,** as now, there when that tool has something to show.
- **One view for packages,** whatever the language.
- **Settings and exported approvals as now:** `rox.*` and `rox-approvals.json`, `vox.*` and `vox-approvals.json`, and so `box.*` and `box-approvals.json`.

### Rules that the extension keeps

- Nothing runs in a workspace that isn't trusted.
- Opening a folder starts no proof and no download, and reaches no network. Nothing starts until someone asks.
- It never edits a source file. Only rat's commands write to a project, and then the extension first shows what will be written, and asks.
- It shows a claim in its tool's words. A count of checks or of tests never becomes "proved".
- Before it shows `proved`, it checks that the report is about the exact bytes on the screen.
- A workspace can't choose the programs that the extension runs. The settings that name them belong to the machine.

### Later: an adapter as a table row

Rox's adapter is 200 lines and mostly turns Rox's report into verdicts and rows. With `verdicts-1` that is the same for every tool. If each tool also gives its function list and the digest of each rule as data, one adapter in the core can serve all of them, and a tool adds a row: its name, its files, its program.

Vox's own split: the table from its codes to verdicts, the sentences and the rows can become data. Its worker process, the staging of a source with its libraries, TypeSec and the view of the generated AnTT stay code beside Vox. Holding a report against the bytes on the screen stays in the editor, for every tool.

This is a direction, and not part of the first version. Box is the test of it, since it's the first adapter written for a program that isn't ours.

## The den in the editor

rat is to packages what a tool is to functions. `editors/rat` runs `rat`, reads what it prints and shows rows. It knows no language. rat knows which locks a folder has: `rat.lock`, `Cargo.lock`, and later opam's and Blood's.

### What it shows

One row for each package that a lock names.

| rat says | The row |
|---|---|
| The hash in the lock isn't the one that the den signed | An error. It is the only one. |
| Its author took the release back | A warning, with the author's reason |
| Proved | `proved`, and by whom: its publisher, or the den |
| The den proved it again | The date, and with which versions of the other packages. If those aren't the ones that this project has, the row says which they were. |
| Proved, but not for this build | A crate with unsafe code counts as proved in a release build only if the profile has overflow checks, debug assertions and `panic = "abort"`. Without them the row is no plain `proved`, and says what is missing. |
| Proved in part | `partial`, with the counts, and the open functions below it |
| A changed copy | The same, and "changed copy", with each change and its reason |
| It failed when the den proved it again | A warning with the date. A failure says that there is no proof with those versions, and not that the code is wrong. |
| A run didn't finish | `unknown`. No answer is no warning. |
| Not proved, or the den doesn't have it | Said in those words, with no sign of failure |

Each row also says what the package may do: IO, foreign code, axioms, or parts without a proof. Those are rat's grants.

### What a person can do

- **Check the packages against the den** (`rat audit`, `rat cargo --check`). This reads the den, so it happens on request.
- **See what the den knows about one:** its record, its changes, and a link to its page.
- **Use the den's copies** (`rat cargo`). The extension first shows what rat would write. rat writes at once today, so this waits for a dry run.
- **Prove them again here** (`rat cargo --prove`), for whoever would rather not trust the den. The first time, this gets the prover and needs Docker, so the extension asks before.
- **Prepare a release for the den** (`rat publish --to FOLDER`). It ends at a folder for a pull request.
- **Publish with an account.** Only after a question that names the package, its version and the den. Never when a file is saved.

### What it never does

It never reads or keeps a token: `rat login` is for a terminal. It never signs, makes a key, yanks, or writes to the den's record. It never adds a grant. It never changes a lock without showing the change.

### What rat would have to give first

These are gaps that rat's keeper confirmed. Each change to rat needs Alexy's yes.

- **A format name in every `--json` answer,** as `verdicts-1` has. There is none today, and an editor shouldn't read output that can change under it.
- **One document for one answer.** `rat info rox:NAME --json` prints one after another today.
- **The counts of a Blood report** in `rat info blood:NAME --json`.
- **Places in `rat prove --json`,** for an adapter for Rattle.
- **A status of 2 for "no answer".** COMMON.md's 0 and 1 fit `rat prove`. They don't fit `rat audit` and `rat cargo --check`, which give 0 when nothing was taken back and every hash matches, also for a package that is proved in part. Builds rely on that.
- **A dry run for `rat cargo`.**
- **A wrong hash as a row in `rat audit --json`.** Today it stops at the first one with an error.
- **Built programs of rat for each platform, with their hashes.** Its releases have only source today.

Rox proposes one more: the functions of a release as `verdicts-1`.

### Where the two halves meet

Rox ends a check with a line such as "This assumes that 1,461 functions are safe, which Rox couldn't confirm." Many of those are in crates that the project uses, and the den may have a verdict about those very bytes. With `verdicts-1` on both sides, and the hash in the lock to tie them together, the editor can say for how many of them the den has an answer, and which. That isn't in the first version. It is the reason to share the format.

## Blood: Box

### What Blood gives

Blood 0.0.24 answers these as JSON:

| Command | Gives |
|---|---|
| `blood check` | whether the package compiles, and the errors with their places |
| `blood map . --sig` | each signature, with its file and whether it's public |
| `blood profile --prove .` | each function that the prover read, with its overflow and bounds checks, each with a place and `proved` yes or no, and the number of functions that it skipped |
| `blood test --engine native` or `vm` | the tests that ran, compiled and in the interpreter, and what each observed |

`blood lsp` serves errors while typing, hover, definitions and symbols. Blood has no prover besides its compiler. Its `requires` and `ensures` are checked while the program runs.

### What Box is

A small program that asks Blood and writes the shared forms. It has three uses, which is why it's a program and not code in the extension:

- **The editor:** the function list, and `verdicts-1` for a package.
- **A build:** `box check --approved box-approvals.json`, which fails if an approved contract has changed or gone.
- **The den:** the report that `rat den blood` takes in with the source. The den runs Box itself, apart from its key, and never takes an author's own report as its finding. Its present checker is a prototype. With Box, the den's page and the editor count from the same data. The den is being built to count again when a new Blood comes out.

### Verdicts for a Blood function

rat's keeper agrees with these words, as a proposal, so that the den's pages and the editor can use the same ones.

| Blood says | Verdict | Sentence |
|---|---|---|
| Every check in it is proved | `partial` | "Blood proved all 5 overflow and bounds checks in advance." And if it has contracts: "Its contracts are checked while it runs." |
| Some are proved | `partial` | "Blood proved 3 of 5 in advance. The other 2 can stop the program." Each of the two is a reason, with its place. |
| None is proved | `open` | "None of its 5 checks is proved. Each can stop the program." |
| It has no such check | `partial` | "It needs no overflow or bounds check." Nothing was asked, as with a helper in Vox. |
| A run breaks its `ensures`, or stops at one of its checks, and Blood names the function and the input | `refuted` | The input. To be tried. |
| The prover skipped it, or Box doesn't know this Blood | `unknown` | Why |

- **Box never says `proved` for a function.** What Box asks by itself is "no overflow or bounds stop", and that one question can be `proved` in `asked`. It needs words of its own in COMMON.md, beside `safe`, `never panics` and `ends`. The function stays `partial`, because Blood proves no contract, and because a function may stop for other reasons. That changes when Blood proves contracts.
- **A `requires` goes in `given`.** Blood checks it at each call. Nobody proved it.
- **Tests are tests.** They show in the view as tests, with how many cases ran.
- **Skipped functions.** Blood's prover reads no function with type parameters, no intrinsic, and not every function that needs a service. It lists each function that it read, also one without a check, and gives only the number of the others. So Box names them itself: a function with a body that is no test and isn't in that list was skipped. It is `unknown`, with the reason where Box knows it, such as "Blood's prover doesn't read generic functions." No sentence about a whole package says "all" if one of its functions was skipped. rat's keeper tried this with Blood 0.0.24. The den is being built to show each drop's functions as proved, open or skipped.
- **First `blood check`.** Blood's profile still answers for a package that `blood check` refuses. So Box runs `blood check` first, and gives no verdict if that fails. `blood map --sig` also lists the functions of Blood's own library, so Box keeps to the package's files.

### What Blood can have of Rox

| Of Rox | For Blood |
|---|---|
| A verdict above each function, and the whole file at once | Yes, from `blood profile --prove` |
| The view with the reasons, each at its place | Yes |
| A result that goes stale when a byte changes | Yes, the core does it |
| An input that breaks the code | Yes, if `blood test` names the input. To be tried. |
| Rules that a person approved, and a build that holds the code to them | Yes, and it matters more here. A contract in Blood is a check while the program runs. Whoever deletes an `ensures` deletes a check, and nothing says so. An approval does. The den is getting the same guard: a release that removes a `requires` or an `ensures` waits for a person. |
| A report for the den | Yes: the same one as today, from one program |
| Proving more than the compiler does | No. Rattle reads Rust, and nothing reads Blood but Blood. |
| A changed copy that can be proved further | No. The den takes a Blood package as its author published it. |

### What Box leaves to Anomaly

Highlighting, and the language server. The extension doesn't start `blood lsp` in its first version, because that is editing and not verifying, and it is Anomaly's ground.

## OCaml: voxies in the den

### What a verdict of Vox says

From the session that works on Vox:

- **Proved** means: for every input that meets the function's `requires`, the function ends, raises nothing, overflows nowhere, and gives a result that meets its rules. Two AnTT kernels checked that statement, with no axioms.
- **Trusted:** that Vox reads the compiler's typed program correctly, the OxCaml compiler and its runtime, and that memory and stack are enough. The first is the real risk. If Vox gives a library function the wrong meaning, the kernels can't notice.
- **It is about OxCaml.** Vox compiles the source with OxCaml and reads OxCaml's typed tree. It can read source that was written for stock OCaml, if OxCaml compiles it. The verdict holds for the program that OxCaml makes. For a build with stock OCaml it is no verdict. So the shelf starts with OxCaml only, and every release on it says so.
- **It reads a part of the language.** No functors, no floats, and little that has effects. For most packages in opam's repository, many functions would be `unknown` today.

### What opam allows

All of this was tried with opam 2.2.1, the guards with a copy of one of OxCaml's.

- **A repository is plain files:** `repo`, `packages/NAME/NAME.VERSION/opam`, and for HTTP an `index.tar.gz`, which `opam admin index` makes. Any web server can hand them out, and a den is a folder of plain files.
- **A switch reads several repositories, in an order.** An OxCaml switch reads OxCaml's in front of opam's, and TypeSec already adds one of its own. For the same name and version, the first in the order gives the package.
- **A name that two repositories have is one package.** opam takes the highest version that fits, wherever it is.
- **The order of versions is `1.2.3`, `1.2.3+ox1`, `1.2.3+ox1+vox`, `1.2.3+vox`, `1.2.4`.** OxCaml's repository names its changed packages so: `re.1.14.0+ox1`.
- **Whoever asks for exactly `1.2.3` doesn't take `1.2.3+vox`.** A package that is released together with others often asks for their version so.
- **OxCaml's repository guards the 75 packages that it changed.** `re`, `yojson`, `zarith` and `lwt` are among them. A switch with OxCaml takes each only at the versions that its guard names, which for `re` are `1.14.0+ox` and `1.14.0+ox1`. To install any other version of it, opam would have to take `oxcaml` out of the switch. A copy with the same name and version, from a repository in front, goes in.
- **`flags: avoid-version` in an `opam` file works as taking a release back.** opam passes that version by, and still installs it for whoever names it.
- **opam checks an archive against the hash in its `opam` file. It checks no den's signature.** Cargo and `blood pkg add` don't either. rat does.
- **opam builds from more than the archive.** An `opam` file can add patches and extra files, which lie beside it in the repository. 131 of the 188 releases that OxCaml's repository changed are made with patches, and 237 of the 20,021 in opam's. `opam source` gives the tree as it is built, and a switch keeps the patches of what it installed.
- **An `opam lock` file names versions and no hashes.** What was installed, with its hash, is in the switch.
- **An `opam` file holds commands that run at install.** So it is part of a release like the source, and the den records its hash.

### The shelf

A shelf for OCaml beside those for crates and Blood, under the same signature, as rat's design has it for a second language. rat's keeper would first make a shelf a thing of its own in rat's code. Blood is a special case there today.

There are three kinds of package, and the den serves opam only two of them. The folders' names are examples.

| Kind | What opam gets from the den | What the den keeps |
|---|---|---|
| As its author published it, in opam's or OxCaml's repository | Nothing. opam gets it where it always did. | The report, under the hashes of all that opam builds from: the archive, and each patch and extra file that the `opam` file adds, in order. And those parts, where the license lets the den pass them on, so that it can be proved again. |
| First published in the den, such as Aurox | Its `opam` file and its archive, in `opam/new/` | The same, and the hash of the `opam` file |
| A changed copy | Its `opam` file and its archive, in `opam/vox/`, at a version that says `+vox`, and `+vox1` for a better copy | The same, the original's hash, and each change with its reason |

**Why the den serves no `opam` file for the first kind.** opam's repository corrects `opam` files after a release, when it turns out what a package needs. A den may never change a release. Its copy of such a file would grow old, and in front of opam's it would hide the corrections. Nothing has to be replaced here, so nothing is served. rat finds the report from the hashes of what the switch built from. The archive's hash alone isn't enough: OxCaml's `re.1.14.0+ox1` is an archive from its authors with patches on it, and a report under the archive's hash could be about code that nobody compiled. opam's files name an archive by SHA-256 or SHA-512, so the den keeps both. A hash that is only MD5 doesn't count as the same bytes.

**Why a changed copy says so in its version.** A lock for opam has no hashes, so a copy with the original's name and version would show nowhere. A version shows in every lock and every listing. A project that doesn't add `opam/vox/` never gets a copy. A better copy needs no second registry: Cargo's `[patch]` takes only the same name and version, so a roxie has to stand in for the original, and its second revision needs a registry of its own.

**What the version can't do:**

- **A copy starts from the version that a project would get.** If that is `re.1.14.0+ox1`, a copy of the plain `1.14.0` would drop OxCaml's change.
- **A package that OxCaml's repository changed takes no copy this way,** because of its guard. *Proposed:* no changed copies of those 75 for now. A copy of one would have to keep the name and the version and come from a repository in front, as a roxie does. Then no lock shows it, and only rat can tell it from the original.
- **If OxCaml's repository changes a package later,** a switch that takes that release goes back to OxCaml's version, and leaves the den's copy out. rat then says that the den's report isn't about what is installed.
- **A copy can mean more copies,** of the packages that ask for exactly its version.

**Versions.** rat and its record of proofs hold versions as Cargo writes them. OCaml has `v0.17.0`, `20230101` and `1.14.0+ox1`. This shelf needs opam's order of versions, in rat and in the record.

**Taking a release back.** The den records the `opam` file as it was published, and that hash never changes. What it serves is that file with one change that rat derives and merges in, the flag `avoid-version`, so that `rat den check` can make the served file again. rat writes `index.tar.gz` itself, the same from the same input, so that the check can compare it. It changes with each list, as `den.json` does.

**A name that somebody takes later.** A name that is first published in the den can appear in opam's repository afterwards, from somebody else. opam then sees one package and takes the higher version. *Proposed by rat's keeper:* no marks in names. The den refuses a taken name when it takes a package in, repeats that check with every new list, and shows a clash on the package's page. `rat opam --check` fails if what is installed isn't what the den signed. So a clash can't pass unnoticed for whoever uses rat. For whoever uses only opam it can, and only publishing the package in opam's or OxCaml's repository as well prevents that.

### `rat opam`

What `rat cargo` is for Cargo:

- It adds the den's repository to a switch, and the one with the changed copies only on request.
- It says for each package what the den knows: what is proved, what is open, what changed.
- It holds what is installed against the list that the den signed, which opam can't do. It reads the project's `opam lock` file first, since a project commits that. `rat opam --check` compares with what the switch has installed, in CI too. Dune's lock folder can come later.
- `rat opam --remove` goes back.

### What a release has to say

rat's keeper wanted these settled before the den takes the first OCaml package. The answers are Vox's.

| Question | Answer |
|---|---|
| The report | `vox verdicts DIR`, as `verdicts-1`, with the open functions listed. Beside it the second document: Vox's version, the hash of each kernel, the compiler's version, the integer size, the options, and the hash of each file that was read. The den also needs the hash of the source tree as opam unpacked and patched it, the hash of each part, and the versions of the packages that it was built with, as for a crate. |
| How a release is checked | Apart from any key, in a container with no network, because a build runs the author's commands. It needs the OxCaml switch with the libraries that the package uses, a `vox`, and the two AnTT programs, which `vox` runs directly. A small file takes seconds, the 163 claims of Vox's own suite about a minute, larger packages minutes. |
| When a new version breaks the old | An approved rule has a digest, and `vox check --approved` stops at one that changed or is gone. Vox can't say whether a changed rule is stronger or weaker, so every changed rule counts as breaking until a person says otherwise. For the types, OCaml's own check of a signature can say whether the new `.mli` fits where the old one did. Nobody has built that. |

### Whole or in part

A scute on den.rattle.fast has to be proved whole. A crate may be proved in part, and its page says function by function what is open. *Proposed by Vox and Rox:* a module on this shelf as a crate, in part, with the open functions listed. Proof that grows function by function is what the den is for. A package that was written for Vox, such as Aurox, can still be held to more. Alexy decided so.

### `vox` and Aurox through opam

Neither is an opam package today. Vox comes as a download, and Aurox as an archive beside it. Both would be packages that are first published in the den. Aurox is easy. `vox` needs AnTT, which opam doesn't have, so its package has to say where AnTT comes from. opam's `extra-source` brings a file by its hash, and may fit. AnTT's two programs are for Linux on x64, so on a Mac the package would bring the image by its hash and still need Docker.

### The same record as for roxies

Yes, the den can keep track of voxies as it does of roxies:

| For a roxie | For a voxie |
|---|---|
| The original's checksum | The same, with the hash of its `opam` file |
| Each change and its reason, in `roxified.json` | The same. A rule that was added is a change, and a mild one: it is an attribute, and doesn't change what the code does. |
| Rox's report about these very files | Vox's `verdicts-1` about these very files |
| A better copy is revision 2, in `rox/r2/` | A better copy is `+vox1` |
| What stops the crates that aren't proved | The same list, by cause. `verdicts-1` names the cause without the names in the code, so it can be counted. |
| The record of proving again | The same record, under `vox:NAME` |
| "Rox checked it" and "rat proved it" are two statements | "Vox proved it", with Vox's version and both kernels |

Nobody plans many changed copies. The order is Aurox, then one small library without effects as its author published it, then perhaps one copy.

### Libraries that were proved another way

Vermod builds checked Rust and OxCaml modules from Lean, and its compiler writes one only when the proofs check. A report records hashes of the inputs, the statements and the assumptions. Such a library fits these shelves as a package that is first published in the den. Its prover is Lean, and the den's record already names the prover of each entry. This page doesn't design that. It asks only that the OCaml shelf isn't built so that Vox is the one prover it can name.

## Names

Alexy decided the last two of these on 2026-12-26.

| Word | Means | In commands |
|---|---|---|
| scute | A package that is written in Rattle. On den.rattle.fast it is proved whole. | its plain name |
| roxie | A crate that Rox changed so that more can be proved. One as its author published it is just a crate. | `rox:NAME` |
| voxie | An opam module that Vox verified: as its author published it, first published in the den, or changed. The changed one is a changed copy. | `vox:NAME`, and `+vox` in the version of a changed copy |
| drop | A Blood package that the den has checked. The word doesn't say that everything in it is proved. | `blood:NAME` |

- **Commands and files keep plain words.** A word such as drop also means something else to a programmer. The prefix names the shelf, and the record names the prover.
- **A voxie is wider than a roxie:** it is any module that Vox verified, changed or not.
- **A voxie's page says what is open.** A module that is verified only in part is a voxie too. Its page and rat always say how many of its functions are verified and which are open, so the word never stands alone as a claim.

## What it takes

Each step ends with something that works. Everything in rat and the den is a proposal, and nothing of it is promised until Alexy says yes. Whatever is published needs that yes too: a release, a download, a list of the den.

| Step | What | Who |
|---|---|---|
| 1. Data first | Rox writes `verdicts-1` and tests it against the shared cases. That part was done on the day of this page, as `rox verdicts`. The second document, about the run, gets a format. A crate in grotto reads and writes these, for Rox, rat and Box. rat's `--json` answers get a format name. | Rox, Vox, rat |
| 2. One extension | The four changes to the core. Rox keeps the core by hash, as Vox does, which is done too. `editors/vscode` with its pins and a small test for each tool. Until it is released, both extensions stay as they are, and none of their releases waits for it. When it is released with OxCaml in it, Vox's own extension ends. | Rox, with Vox |
| 3. Box | The words for what Box asks, in COMMON.md. The program, its adapter and an example, beside Rox in its repository. The den's present checker and its test packages are the start. BLean is the large Blood program to try it on, if whoever works on it agrees. Then Box's report for the den. | Rox, with rat |
| 4. The den in the editor | `editors/rat`: the view first. Then the commands, and those that write last, when rat has a dry run. | Rox, with rat |
| 5. The OCaml shelf | First a shelf of its own in rat's code, with Blood moved onto it and `rat den check --base` passing as before. Then opam's versions, the intake and `rat opam`. Vox's report from a container. Then the packages, in the order above. | rat, Vox |
| 6. Thinner adapters | The function list and the rules as data. An adapter for Rattle over rat. | all |

## What must not break

From rat's keeper:

- A release never changes and never goes. `rat den check --base OLD` has to pass for the whole den, in all languages. A den gives all its languages or none.
- The number of the signed list only grows. A new key in `den.json` is one that an older rat can skip.
- The record of proofs only grows, failures included.
- `rat.lock` pins by hash. Nothing rewrites a lock without saying so.
- A name stays with its first author, and a new one that is too close to another is refused.
- A release that newly does IO, calls foreign code, uses unsafe code or assumes something waits for a person's yes.
- Strangers' code never runs where the signing key is.
- A published address keeps working.
- `rattle-index/` is in the Foundation's format, and holds only what `cargo rattle prove` accepts.
- Reading a den needs no server, so that anybody can mirror one. There is always a way to publish without a server, by pull request.
- The word "proved" is never used for a check while the program runs, or for a test.

And from COMMON.md: the seven promises hold in every language. Above all, "not proved" is never shown as "wrong", and the checker never edits a person's files.

## What is agreed, and what isn't

- **Rox and Vox agree on:** one extension that is built from pins, with each adapter beside its tool; the image of AnTT in the one extension's download, which Alexy decided where the two had proposed to fetch it at **Check Setup**; the four changes to the core; `verdicts-1` as the form that everything shares, with a second document about the run; OxCaml only on the OCaml shelf at first; a module there proved in part, as a crate; plain words in commands.
- **rat's keeper agrees with, as proposals:** the editor's rules for the den, the words for Blood, no `opam` file for a package that opam's repository has, and a shelf in rat's code before any OCaml.
- **Not settled:** what is marked "to be tried" above.

## What Alexy decided

On 2026-12-26 and 27. rat's keeper confirms its part with Alexy before building it.

1. **One extension, named Rox.** It keeps Rox's name and id, as "Rox for Rust, OxCaml and Blood". Whoever has Rox gets it as the next version and keeps their approvals. Whoever has Vox's extension moves theirs once.
2. **It supersedes Vox's extension.** Vox's releases don't wait for it. When it is released with OxCaml in it, Vox's own extension ends.
3. **Everything is in the download:** `rox`, `vox` and the image of AnTT, so that OxCaml works with no network.
4. **Box** is built by the session that works on Rox, beside Rox in its repository, and rat's keeper reviews its report. The extension doesn't start `blood lsp` in its first version. Anomaly hears of Box when it works on a real package, in a note that Alexy sends.
5. **A module on the OCaml shelf may be proved in part,** as a crate, and one that is proved only in part is a voxie too. Its page and rat always say how many of its functions are verified and which are open.
6. **rat and the den:**
   - A shelf as a thing of its own in rat's code, with Blood moved onto it: yes.
   - The OCaml shelf: yes, all of it, in this order: opam's versions, the intake, `rat opam`, then serving.
   - The first packages: yes to Aurox and to one small library, once the shelf works and their checks pass. rat's keeper asks Alexy once more, in words, before each is published, because publishing can't be taken back.
   - What rat gives the editor: yes to each change under "What rat would have to give first", and to the functions of a release as `verdicts-1`. With a status of 2 for "no answer", `rat audit` and `rat cargo --check` still give 0 when every hash matches.
