# Contributing to contractcontact/contractcontact

Thank you for helping. You should be able to go from this page to a useful first change without asking anyone for permission or secret keys.

## Set up

You need [Rust](https://rustup.rs/) 1.84 or newer.

```bash
cargo test --workspace
cargo run -q -p contractcontact -- --sample
```

Run `cargo fmt --all` and `cargo clippy --workspace --all-targets` before you push. To build the example contract you also need `rustup target add wasm32v1-none` and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli). Then run `stellar contract build` in `examples/vault`.

Your opinion on the [draft](standard/README.md) is as useful as code, above all if you write contracts or report security problems.

### Change the format

1. Agree on the change in an issue first.
2. Update `standard/README.md`, the reader and the helper together.
3. Add a valid and an invalid case to `testdata/make.py`, then run `python3 testdata/make.py`.

Then read [docs/architecture.md](docs/architecture.md). It shows which files to change for common tasks.

## Pick an issue

1. Choose an open issue that is not assigned and does not depend on an unfinished one.
2. Comment that you want it, with one or two sentences on how you would do it.
3. Wait to be assigned, so that two people do not do the same work.

If there is no issue for your idea, open one before you write code.

## What an issue contains

- the problem, in two or three sentences
- the files or part of the project involved
- what is out of scope
- checks a reviewer can tick off
- the exact test to run
- anything it depends on

If one of these is missing, ask in the issue. That is our mistake, not yours.

## Rules for this project

- Never put a real person's private contact details in examples or tests. Use `example.org`.
- Do not call the format a standard until Stellar accepts it.
- A contact is a claim by the author. Never present it as proof of identity.
- Any change to the format needs a valid and an invalid example.
- The reader must treat every note as untrusted text.

## Pull requests

- One issue per pull request. Write `Closes #12` in the description.
- Say what changed, why, and how you tested it.
- Add or update a test. For a bug, the test should fail without your fix.
- Update the README if you changed what the project can do.
- You may use AI tools, but you must understand and be able to explain every line you submit.

A maintainer reviews each pull request and may ask for changes. If you hear nothing for a few days, leave a comment.

By contributing, you agree that your work is released under the [Apache License 2.0](LICENSE).
