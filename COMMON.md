# What Rox and Vox share

Rox checks Rust and Vox checks OxCaml. A person who knows one should be able to use the other. This page names the ideas that both have, says where they differ and why, and gives the rule for keeping them aligned.

It began in the Rox repository. It was written on 2026-12-22 from Rox's code and from Vox 0.7.2, and corrected the same day by the session that works on Vox.

## The promise to the user

1. You keep your language, compiler and files. The checker never edits them.
2. Ask about one function. The checker follows what it calls.
3. You learn something before you write a rule.
4. A claim names what was proved, by what, about which exact bytes.
5. "Not proved" is never shown as "wrong". Only a concrete input shows that code is wrong.
6. What is outside the proof is listed, not left for the reader to notice.
7. When a rule changes, a person reads it again, even if the new proof passes.

## Ideas

| Idea | Vox today | Rox today | Shared form |
|---|---|---|---|
| **Function** | Top-level binding, by the compiler's parser | Any `fn` with a body, by Rox's own scan | A name, a byte range, a name range and the source's SHA-256 |
| **Snapshot** | The visible text of the module and its companions | The visible text of the crate's files | Each file's exact bytes. A result is dropped if any of them changes. |
| **Safety** | No out-of-bounds read, no wrapped number | No undefined behavior. Panics are a separate question. | Always say which of the two is meant |
| **Requires** | `[@@vox.requires valid]` | `//@ panics only when high < low`, or `//@ requires i < v.len()` on an `unsafe fn` | A condition on the caller. See the difference below. |
| **Ensures** | `[@@vox.ensures correct]` | `//@ ensures result <= 100` | True of each result that is returned |
| **Invariant** | `[@@vox.invariant counted]` | `//@ invariant low <= high` | True each time the loop's condition is tested |
| **One rule helps another** | A property may use the ones above it in the file. If one fails, the whole check is refused. | `//@ ensures` of a function helps wherever it's called, in any order in the file. If it fails, Rox withdraws it and checks the callers again without it. | A checker may use what it has proved, and never what failed. Whatever rests on a failed rule isn't shown as proved. |
| **Ending** | AnTT checks that the generated definitions end. Callbacks and tasks are assumed to. | Only on request, with `--ends` | Say so whenever a claim leaves it out |
| **Approval** | A SHA-256 of the typed rule and every definition it uses | A SHA-256 of the signature, the rules and the fields of each struct that they lead to | A digest of all that a person must read. The editor keeps it outside the project, and can export it. |
| **Who relies on a rule** | From V67, the direct and indirect callers of a changed rule | A caller is checked against its callee's rule, but isn't listed | Name them when a rule changes |
| **Outside** | Listed per module | `not confirmed`, with the reason | Listed, with a reason |
| **Reuse** | Same inputs, same evidence. From V67, a caller's kernel run is reused if its generated AnTT is identical, byte for byte. | Same files and same Rattle, same answer | A key over everything that could change the answer |

## Verdicts

Both editors show one of these five, with these icons.

| Verdict | Means | Vox | Rox |
|---|---|---|---|
| `proved` | The function meets its rule, or is safe and never panics if it has none | Verified | safe, never panics, or only when its rule says. With `--ends`, it also ends. |
| `partial` | Something was proved, but not all that a reader may expect | No direct claim | safe, but it may panic, or `--ends` was asked and it isn't proved to end, or it is safe only if the functions set aside are |
| `refuted` | A concrete input breaks it | V110 | A call that Rox ran breaks an `ensures`, which takes `--examples`. Rox also shows an input that panics then, but a function that may panic breaks no claim, so it stays `partial`. |
| `open` | Rox or Vox couldn't prove it. The code may still be right. | V302, V303, V402 | not proved safe, or a rule isn't proved |
| `unknown` | There is no verdict, because the code is unsupported or a tool failed | V201, V202, V301, V304, V401, V501 | not confirmed |

A tool says `refuted` only if three things hold. The input meets what the function requires. The result on that input was computed, by running the compiled code or by following the code exactly, with the overflow behaviour that the claim is about. And the input is in the report, so that a person can repeat it. An input that was only suggested, with no result computed, or one that can't be held against the `requires`, leaves the function `open`. Rox runs the compiled code: only a function without a `requires`, in a build with overflow checks, and a call that panics counts for nothing. Vox follows the code, and `vox diagnose --run` also runs it.

An approved rule that has changed (V306 in Vox) is not a sixth verdict. The proof passes and the reader has something to do. The verdict stays `proved`, but the title and the link above the function show a warning in its place, and there is a problem at the function. That holds for every function that a check covers, and also when an approved rule is deleted. If a proof passes but its rule couldn't be compared, the title says that instead. A failed proof keeps its own words.

## Verdicts as data

`vox verdicts` writes this from Vox 0.8.0 on, and `rox verdicts` from Rox 0.3.0 on.

Both tools give their verdicts to other programs as `verdicts-1`:

```json
{
  "format": "verdicts-1",
  "tool": "vox",
  "unit": "dials",
  "functions": [
    {
      "file": "src/dial.ml", "function": "limit", "line": 3,
      "verdict": "open",
      "given": ["requires small"],
      "asked": [{"text": "safe", "verdict": "proved"}, {"text": "ensures correct", "verdict": "open"}],
      "why": [{"cause": "needs a proof", "message": "limit needs a proof of `out <= 100` on this path", "file": "src/dial.ml", "line": 5}]
    }
  ]
}
```

- **Every function that the check was about is listed**, also when one problem stopped the check. A reader never has to work out what is missing. If Rattle takes too long for a whole crate, `rox verdicts` still lists each function, without a verdict and with that cause, and ends with status 2.
- `function` is the name that the function list uses. A file has it once. `file` is relative to the folder of what was checked and uses `/`, as in a file of approved rules. Neither is empty, and a reader refuses a report in which one is. For a crate, that is the folder of its package, so a file of it is `src/lib.rs`.
- `verdict` is one of the five above. `given` lists what was taken for granted, such as a condition on the caller. Nobody proved it here.
- `asked` lists what was to be proved, each with its own verdict. That is the function's rules, and also what the tool asks by itself, in words that never change: `safe` for both tools, and `never panics` and `ends` for Rox. It is empty only if nothing was asked. If a function fails and the tool can't say at which of these, they are `unknown`. If it can, as Rox can for a rule that a call breaks, that one is `refuted`.
- `why` says what stands in the way. It is empty for `proved`, and has at least one reason for every other verdict.
- `cause` is the reason without the names in this code, so that the same reason reads the same everywhere. `message` is what the tool tells a person. The place can be in another function or file. If a tool ran out of time or memory, the cause says in which step, if that is known.
- Two fields are only there if they say something. `unit` names what was checked, such as a crate and its version. `waitsFor`, in a reason, names another unit that has to have a verdict first.
- Something is said once. The number of functions that wait for a cause isn't in the report, because it follows from it: count each function whose verdict is `unknown` once for each different cause.
- It is no evidence. A report says what a tool found, and an editor still checks the tool's own report before it shows `proved`.

`editors/core/test/cases/verdicts-1.json` has reports to accept, with those counts, and reports to refuse. `editors/core/test/verdicts-1.ts` reads one, so each tool can also test what it writes. For a program in Rust, the crate `grotto-verdicts` in `verdicts` reads and writes this form, and its tests hold it to the same cases.

## Differences that should stay

- **Rules are written differently.** Vox names a predicate that is ordinary OxCaml, so it can also be run and tested. Rox writes an expression in a comment, because Rust has no place for a clause that `rustc` accepts without a macro crate. Both read as code and neither needs AnTT.
- **A failed condition means something else.** Breaking Vox's `requires` leaves the function unspecified. Breaking Rox's `panics only when` makes it panic, which is defined. So Rox doesn't call it `requires`. It keeps that word for an `unsafe fn`, where a failed condition is undefined behavior.
- **The unit of work differs.** Vox proves the selection. Rox checks the crate and shows each function.
- **The evidence differs.** Vox replays its proof with two AnTT kernels and shows the generated AnTT. Rox relies on Rattle's build, and has no proof file to open yet. The editor names the evidence and doesn't suggest that they are equal.

## Approvals that travel

An approval in the editor is private, and is the only one that the editor trusts. Before it records one, the editor shows the rule in a question and waits for the person's answer. A command from another extension or from the project gets that same question, and can't answer it. On request, the editor exports the approvals of a file to `rox-approvals.json` or `vox-approvals.json`, for the project to commit. A person reviews that file like any other change, and a build holds the code to it, as with `rox check --approved FILE`.

The format is `approved-rules-1`, for both tools:

```json
{
  "format": "approved-rules-1",
  "tool": "rox",
  "rules": [
    {"file": "src/lib.rs", "function": "midpoint", "digest": "…", "contract": {"rules": ["panics only when high < low"]}}
  ]
}
```

- It is the same on every machine. `file` is relative to the file's own folder and uses `/`. There is no full path, name, date or tool version. The rules are sorted.
- `digest` decides. `contract` is there so that a reviewer can read what was approved, and nothing is compared with it.
- **The editor writes this file and takes no approval from it by itself.** Otherwise an edit to the project could approve itself.
- A person can ask the editor to take approvals from it, with **Import Approved Rules…**, for the file that was just verified. Whoever moves from one extension to another keeps their approvals that way. The editor compares each rule in the file with the code as it is:
  - One that is the same is shown as the tool reads it now, and counts once the person has chosen it. So an approval is still something that a person said yes to in this editor. Nobody else can choose: in the extension that people have, the command takes no list of rules from whoever calls it.
  - One that the code no longer has is marked. It shows as changed or gone, as it would where it was approved. A mark never counts as approved, also if the code gets that rule again. A rule of a function that the source no longer has is gone too.
  - One of a function that the check said nothing about is named as not verified yet, and nothing else happens to it. So every rule that the file has for the source is accounted for, and nobody takes an import for whole that wasn't.
  - What was approved in this editor stays as it is.
- A build fails if a rule has changed or gone. It says so if it couldn't compare one.

## One editor, two adapters

`editors/core` has everything about VS Code that isn't about a language: the links above functions, the results view, snapshots, stale results, cancelling, approvals and comparing rules. It must never mention a language or a tool, and a test checks that. `core/manifest.ts` makes most of `package.json`. Each extension is a short `manifest.json` and an adapter with these parts, whose types are in `core/types.ts`:

| Part | Job |
|---|---|
| `id`, `name`, `extension` | Prefix commands and settings, and choose files |
| `outline({file, text, options, signal})` | Find the functions. It starts no proof. |
| `capture({file, outline})` | Say which files make up the snapshot |
| `check({snapshot, id, options, signal, progress})` | Run the tool, with progress and a way to cancel |
| `read(report, snapshot, id)` | Check the report, then give each function a verdict, a sentence and rows for the view |
| `rule(result, id)` | Give what has to be read, and its digest. `undefined` says that there is no rule, and `null` that it couldn't be read, as when a proof fails. |
| `commands({context, register, reset, options, log, window, current})` | Add the tool's own commands, such as opening a proof |
| `setup({options, signal, progress})` | Get the tools ready, and say what is there. An error says what is missing. |
| `example` | Name a file in the extension to try things on. The person gets a copy. |
| `affectsOutline(filename)` | Say whether a change to this file makes every function list stale |
| `agrees(snapshot, outline)` | Say whether the files are still the ones that the function list was made from |
| `dispose()` | Stop anything that stays up between checks. It is called when settings change and at the end. |

Vox's checks of its own report, such as both kernels and no axioms, stay in Vox's adapter. The core shows only what an adapter's `read` accepted. All parts after `read` can be left out. `offers` in `manifest.json` names the commands that go with them: `checkSetup`, `openExample`, and `verifyFile`, which lists each function that one check gave a verdict. From that list a person goes to one function, and only there can they approve its rule. `editors/core/test/toy` is the smallest whole adapter.

An extension can hold several tools. `manifest(whole, tools)` then makes one `package.json`. Each tool has its commands, its view and its settings under its own id, and its files are in a folder that has its id for a name. A tool that names a command or a setting outside its own id is refused, also when it is alone in its extension, because the editor gives a tool only the settings that begin with its id.

`installAll(context, adapters)` installs the tools of such an extension, each apart. A tool sees a folder of its own in the extension, where its program and its example are, and folders of its own for what it keeps, so an adapter is written once, for an extension of its own and for a shared one. If a tool can't start, it says so, what it had added is taken away, and the others work. `test/toys` tries that in a real VS Code, with three tools of which one can't start.

The editors are written in TypeScript only. `tsc` compiles them to plain JavaScript without a bundler, and Node runs the tests and `dev/` as they are. Nothing that only builds or tests them ships in an extension. The types of one tool's report stay beside its adapter, since the core names no tool.

## Keeping them aligned

- A new idea goes into this page before it goes into either tool. If only one tool can have it, the page says why.
- A change to the core is tested with the toy adapter and Rox's in a real VS Code, and with Vox's when Vox takes the new copy.
- The words in the verdict table are the words in both editors.
- The core and this page live in the grotto repository, and change there by pull request. Rox and Vox each take a copy of `editors/core` with its commit and hashes, and a test there fails if the copy was edited.

## What each could take from the other

- **Rox from Vox:** an input that breaks a rule, `--only`, a worker that stays up between checks, and an offline image in the VSIX.
- **Vox from Rox:** what a function does without any rule, the verdict on every function at once, and a cache that also keeps failures, so that asking again about code that fails is quick.

## When a verdict goes stale

A verdict goes when any file that it depends on has other bytes. VS Code's file watchers can miss a change, so the core also compares the files every few seconds while it shows a verdict. This came up when Rox began to answer from memory in 0.05 seconds, before a new watcher was up.

## Exit status

Both tools give 0 if everything is proved. They give 1 if there is an answer and it is anything else, which includes code that the tool can't read, and a function in Rox that may panic. A helper in Vox that has no claim of its own is `partial` and doesn't count against 0, because nothing was asked about it. They give 2 if there is no answer, because a tool is missing, failed or ran out of time. A run that someone stops gives neither 0 nor 1. With several failures, report the earliest in the project's order.

Both test how they compare approved rules against `editors/core/test/cases/approved-rules-1.json`. For a program in Rust, `approved` in the crate `grotto-verdicts` compares such a file and makes the digest of a rule, and its tests hold it to the same cases.
