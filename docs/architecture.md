# Architecture

This repository holds a draft standard, a helper that writes a contact into a contract, and a reader that gets it back. This page shows how they fit together, for people who want to change them.

## The parts

| Folder | What it is | Runs |
|---|---|---|
| `standard/` | The rules in words. The code follows this text | |
| `helper/` | The macro `security_contact!` and the checks behind it | While a contract is being built |
| `reader/` | The library function `read` and the command line | On anybody's computer |
| `examples/vault/` | A small contract that uses the helper | On Stellar |
| `survey/` | Reads the whole state of the network and counts contacts. Uses the reader | Once a week on GitHub, or on anybody's computer |
| `testdata/` | Contract files, and the answer each must give | In the tests |

The helper and the reader share no code. The helper's checks must work inside the Rust compiler (`const fn`), where most of the standard library is not available. A test runs both on the same values, so that they cannot drift apart.

## One reading from start to end

```mermaid
flowchart LR
    A[contract file] --> B[wasm.rs<br/>find the notes]
    B --> C[meta.rs<br/>split into keys and values]
    C --> D[lib.rs<br/>apply the standard]
    E[date.rs<br/>today] --> D
    D --> F[found, missing,<br/>expired or invalid]
```

`read` receives today's date instead of asking for it, so a test gives the same answer on every day.

## When something is wrong

| What was found | Status |
|---|---|
| No security notes at all | `missing` |
| A valid contact with a date in the past | `expired`. The last day itself still counts |
| The same key twice | `invalid` |
| A policy or date without a contact | `invalid` |
| A hidden character, a space, or more than 256 bytes | `invalid` |
| A link that is not `https://`, or has a user name or port in it | `invalid` |
| A file that is damaged or is not a contract | `invalid` |

`missing` means that the author said nothing. `invalid` means that something is wrong and nobody should trust the contact.

Exit codes: `0` a valid contact, `1` missing, expired or invalid, `2` wrong usage or an unreadable file.

## The survey

```mermaid
flowchart LR
    A[state files of<br/>the network] --> B[bucket.rs<br/>contracts and code]
    B --> C[part.rs<br/>one small text file<br/>for each state file]
    C --> D[count.rs<br/>newest entry wins]
    D --> E[totals]
```

The network keeps its state in files of different age. An entry in a newer file replaces the same entry in an older one, so the parts are put together newest first.

## What must stay true

- The survey shows totals and never a contract.
- Doubt means `invalid`. The reader never picks one of two answers.
- A damaged file never crashes the reader.
- The output says that a contact is a claim, not proof of who the author is.
- Neither the helper nor the reader has dependencies. The contract that uses the helper brings `soroban-sdk` itself.

## Where to change things

| Task | Files |
|---|---|
| Change a rule | Open an issue first. Then `standard/README.md`, `reader/src/lib.rs`, `helper/src/lib.rs` and `testdata/` in one pull request |
| Add a test file | `testdata/make.py` and `testdata/expected.json`. [contractcontact-js](https://github.com/contractcontact/contractcontact-js) then copies them |
| Add a key | The same as for a rule. Please say why the three existing keys are not enough |
| Change what the command prints | `reader/src/main.rs` |
| Change what the survey counts | `survey/src/part.rs` for what is kept, `survey/src/count.rs` for the totals |
| Write a reader in another language | A new repository that passes every file in `testdata/` |

## Before you change a rule

The sections "What must stay true" and "When something fails" describe promises to users. If your change breaks one of them, open an issue first so that we can discuss it.
