# contractcontact

**A simple, shared way for a Stellar contract to say who to contact about a security problem.**

![Status](https://img.shields.io/badge/status-design%20stage-orange.svg) [![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> **Status:** design stage. There is no working code yet, and the format below is a first draft for discussion. It is **not** an accepted Stellar standard.

## Contents

[Problem](#the-problem) · [Solution](#the-solution) · [Draft format](#draft-format) · [How it will work](#how-it-will-work) · [Try it by hand](#try-the-idea-by-hand) · [Roadmap](#roadmap) · [Contributing](#contributing)

## The problem

Suppose you find a flaw in a contract that holds people's money. All you have is an address made of random-looking letters. Who do you tell?

You could post in a public chat, but attackers read those too. You could search for the team and hope you find the right one. Meanwhile the money is at risk.

Websites solved this with [`security.txt`](https://www.rfc-editor.org/rfc/rfc9116), a small file in a known place. Solana programs have [`solana-security-txt`](https://docs.rs/solana-security-txt/). We looked through Stellar's proposals and documentation in December 2026 and found no equivalent.

## The solution

Put the contact inside the contract itself. It then travels with the code, and anybody with the address can read it.

Stellar already has the right place. [SEP-46](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0046.md) lets a contract carry small key and value notes, and leaves it to other standards to agree on key names. That agreement is what is missing, and it is what this project proposes.

This repository will hold three things:

1. **The draft standard:** which keys to use and what they mean
2. **A Rust helper:** adds the notes and catches mistakes while the contract is being built
3. **A reader:** shows the contact for a contract address or file

## Draft format

Everything here is open to change.

| Key | Required | Example | Purpose |
|---|---|---|---|
| `security_contact` | Yes | `mailto:security@example.org` | Where to send a private report |
| `security_policy` | No | `https://example.org/security` | Rules, and whether rewards exist |
| `security_expires` | No | `2027-12-31` | When to stop trusting this contact |
| `source_code` | No | `https://github.com/example/contract` | Where to read the code |

Questions we need to answer together:

- Should a contact be a web link, so that it can change without upgrading the contract?
- What should a reader do when a contact has expired?
- How should several contacts be written?
- Do any of these keys overlap with an existing Stellar proposal?

## How it will work

```mermaid
flowchart LR
    A[Contract author] -->|adds contact| B[Rust helper<br/>checks the format]
    B --> C[Contract file<br/>with SEP-46 notes]
    C --> D[Stellar network]
    E[Security researcher] -->|contract address| F[reader]
    D --> F
    F --> G[Private contact]
```

### Decisions and why

- **Build on SEP-46.** Existing tools can already read these notes, so there is less to invent and less to maintain.
- **Few keys.** A form that takes one minute gets filled in. Only the contact is required.
- **Check at build time.** A typing mistake in a deployed contract can be expensive to fix.
- **Public by design.** Anything placed in a contract can be read by everyone and may stay readable forever. Use a team address, never a personal one.

### What a contact does not prove

Anybody can write any contact into their own contract. The notes say what the author **claims**. They do not prove who the author is, and they do not mean that the contract is safe.

## Try the idea by hand

The Soroban Rust SDK can already add notes to a contract:

```rust
use soroban_sdk::contractmeta;

contractmeta!(key = "security_contact", val = "mailto:security@example.org");
```

The [Stellar CLI](https://developers.stellar.org/docs/tools/cli) can read them back:

```bash
stellar contract info meta --wasm contract.wasm
```

What is missing is agreement on the names, a check for mistakes, and a tool that turns the answer into "contact these people".

## First version

It is finished when all of these are true:

- [ ] The draft explains every key with a valid and an invalid example.
- [ ] A sample contract carries a contact, and the reader prints it.
- [ ] The helper refuses a badly written contact with a clear message.
- [ ] The reader handles four cases: valid, missing, expired and badly written.
- [ ] Everything runs on a saved contract file without a network.

Planned layout:

```text
standard/        the draft and its examples
helper/          Rust crate for contract authors
reader/          command-line reader
examples/        small sample contract
testdata/        contract files with good and bad notes
```

Planned language: Rust, because Stellar contracts are written in it.

## Roadmap

| Stage | Work |
|---|---|
| 1. Agree | Discuss the draft in issues and settle the keys |
| 2. Prove it | Sample contract, helper and reader |
| 3. Propose it | Submit to the [Stellar proposal process](https://github.com/stellar/stellar-protocol/tree/master/ecosystem) |
| 4. Spread it | [JavaScript reader](https://github.com/contractcontact/contractcontact-js), wallets and explorers |
| 5. Measure | Count how many live contracts have a contact |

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
