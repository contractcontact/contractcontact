# contractcontact

**A simple, shared way for a Stellar contract to say who to contact about a security problem.**

[![CI](https://github.com/contractcontact/contractcontact/actions/workflows/ci.yml/badge.svg)](https://github.com/contractcontact/contractcontact/actions/workflows/ci.yml) [![Malware check](https://github.com/contractcontact/contractcontact/actions/workflows/malware.yml/badge.svg)](https://github.com/contractcontact/contractcontact/actions/workflows/malware.yml) ![Status](https://img.shields.io/badge/status-early%20version-yellow.svg) [![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> **Status:** the reader and the Rust helper work. The format is a first draft for discussion and is **not** an accepted Stellar standard, so do not use it in a real contract yet.

## Contents

[Problem](#the-problem) · [Solution](#the-solution) · [Quick start](#quick-start) · [Draft format](#draft-format) · [How it works](#how-it-works) · [Roadmap](#roadmap) · [Contributing](#contributing)

## The problem

Suppose you find a flaw in a contract that holds people's money. All you have is an address made of random-looking letters. Who do you tell?

You could post in a public chat, but attackers read those too. You could search for the team and hope you find the right one. Meanwhile the money is at risk.

**We counted, and no contract on Stellar's main network carries a contact.** On 25 December 2026 there were 73,035 contracts with 2,249 different pieces of code stored, and none had one. [How we counted](survey/README.md)

Websites solved this with [`security.txt`](https://www.rfc-editor.org/rfc/rfc9116), a small file in a known place. Solana programs have [`solana-security-txt`](https://docs.rs/solana-security-txt/). We looked through Stellar's proposals and documentation in December 2026 and found no equivalent.

## The solution

Put the contact inside the contract itself. It then travels with the code, and anybody with the address can read it.

Stellar already has the right place. [SEP-46](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0046.md) lets a contract carry small key and value notes, and leaves it to other standards to agree on key names. That agreement is what is missing, and it is what this project proposes.

This repository holds three things:

1. **The draft standard:** which keys to use and what they mean
2. **A Rust helper:** adds the notes and catches mistakes while the contract is being built
3. **A reader:** shows the contact in a contract file

## Who it is for

| Person | Question it answers |
|---|---|
| Contract author | How do I make sure that a warning reaches me? |
| Security researcher | Who do I tell about this flaw, in private? |
| Wallet or explorer | Can I show a security contact next to a contract? |

## Quick start

You need [Rust](https://rustup.rs/) 1.84 or newer. No account or key is needed.

```bash
git clone https://github.com/contractcontact/contractcontact
cd contractcontact
cargo run -q -p contractcontact -- --sample
```

```text
found
  contact  mailto:security@example.org
  policy   https://example.org/security
  expires  2027-12-31
  This is what the author claims. It does not prove who they are.
```

### Read a live contract

Download it with the [Stellar CLI](https://developers.stellar.org/docs/tools/cli), then read the file. Almost every contract will say `missing` today, because the format is new.

```bash
stellar contract fetch --id <CONTRACT> --network mainnet --out-file contract.wasm
cargo run -q -p contractcontact -- contract.wasm
```

| Exit code | Meaning |
|---|---|
| 0 | A valid contact was found |
| 1 | The contact is missing, expired or invalid |
| 2 | Wrong usage, or the file could not be read |

### Add a contact to a contract

```rust
contractcontact_helper::security_contact!(
    contact: "mailto:security@example.org",
    policy: "https://example.org/security",
    expires: "2027-12-31",
);
```

A badly written contact stops the build with a clear message. [examples/vault](examples/vault) is a complete contract that does this. The crates are not on crates.io while the format is a draft.

## Draft format

The full draft, with rules for authors and readers, is in [standard/README.md](standard/README.md). Everything is open to change.

| Key | Required | Example | Purpose |
|---|---|---|---|
| `security_contact` | Yes | `mailto:security@example.org` | Where to send a private report |
| `security_policy` | No | `https://example.org/security` | Rules, and whether rewards exist |
| `security_expires` | No | `2027-12-31` | The last day to trust this contact |

Questions we need to answer together:

- Should several contacts be possible, and how are they written?
- If there is no contact, should a reader look at the project's website?
- Should an expired contact be shown at all?

## How it works

```mermaid
flowchart LR
    A[Contract author] -->|adds contact| B[Rust helper<br/>checks the format]
    B --> C[Contract file<br/>with SEP-46 notes]
    C --> D[Stellar network]
    E[Security researcher] -->|downloads the contract file| F[reader]
    D --> F
    F --> G[Private contact]
```

### Decisions and why

- **Build on SEP-46.** Existing tools can already read these notes, so there is less to invent and less to maintain.
- **No key for the source code.** An earlier version of this draft had one. [SEP-55](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0055.md) already proposes `source_repo` for that, and two names for one thing would help nobody.
- **Doubt means invalid.** Two contacts, a hidden character or a link with a user name in it are refused. An attacker could use each of them to show different things to different people.
- **Few keys.** A form that takes one minute gets filled in. Only the contact is required.
- **Check at build time.** A typing mistake in a deployed contract can be expensive to fix.
- **Public by design.** Anything placed in a contract can be read by everyone and may stay readable forever. Use a team address, never a personal one.

### What a contact does not prove

Anybody can write any contact into their own contract. The notes say what the author **claims**. They do not prove who the author is, and they do not mean that the contract is safe.

## What works and what does not

| Works now | Not yet |
|---|---|
| Adding a contact with the Rust helper, checked while the contract is built | Agreement on the draft from anybody outside this project |
| Reading it back, with four clear results | Reading a live contract by its address. The Stellar CLI downloads the file first |
| The same answers in Rust and [JavaScript](https://github.com/contractcontact/contractcontact-js) | Published packages on crates.io and npm |
| Refusing damaged files and misleading links | Helpers for other contract languages |

## Project structure

```text
standard/        the draft: rules for authors and readers
reader/          Rust library and command line (no dependencies)
helper/          Rust macro for contract authors (no dependencies)
examples/vault/  a small contract that uses the helper
survey/          counts how many live contracts have a contact
testdata/        contract files, and the answer each must give
```

[docs/architecture.md](docs/architecture.md) explains how the parts work together, what happens when something fails, and which files to change for common tasks.

## Tests

```bash
cargo test --workspace
```

- Every file in `testdata/` must give the answer in `expected.json`. Readers in other languages use the same files.
- The helper and the reader are tested against each other, so that a contact that builds is also a contact that reads.
- GitHub also builds the example contract, reads the contact back, and checks that a bad contact stops the build.

## Roadmap

| Stage | Work |
|---|---|
| 1. Prove it (done) | Sample contract, helper and reader |
| 2. Agree (now) | Discuss the draft in issues and settle the keys |
| 3. Propose it | Submit to the [Stellar proposal process](https://github.com/stellar/stellar-protocol/tree/master/ecosystem) |
| 4. Spread it | [JavaScript reader](https://github.com/contractcontact/contractcontact-js), wallets and explorers |
| 5. Measure (first count done) | [Count how many live contracts have a contact](survey/README.md), every week |

## Similar work

- [solana-security-txt](https://docs.rs/solana-security-txt/) does this for Solana and is our main inspiration.
- [Sorosign](https://github.com/AzrielTheHellrazor/sorosign) deals with rewards for security reports, not contact details.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. In short: pick an open issue, say you are taking it, keep the pull request to that one issue, and include a test.

We plan to apply to the [Stellar Wave on Drips](https://www.drips.network/wave/stellar), where contributors earn points for finished issues. **This repository is not listed there yet.** Until it is, contributions are welcome but earn no Drips points.

## Security

Please do not open a public issue about a security problem. [SECURITY.md](SECURITY.md) explains what to do.

## Related projects

This is one of six open-source projects that help people check whether the Stellar software they depend on is safe. Each one works alone.

| Project | Problem it looks at |
|---|---|
| [impostorwatch](https://github.com/impostorwatch/impostorwatch) | Fake packages that imitate official ones |
| [auditmatch](https://github.com/auditmatch/auditmatch) | Audited code that changed after the audit |
| [domainwarden](https://github.com/domainwarden/domainwarden) | Project websites taken over by attackers |
| [forkready](https://github.com/forkready/forkready) | Apps that break when the network upgrades |
| [ledgersentry](https://github.com/ledgersentry/ledgersentry) | Ledger data that no longer adds up |

## License

[Apache License 2.0](LICENSE)
