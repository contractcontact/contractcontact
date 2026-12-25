# Draft: security contact for Stellar contracts

**Status: draft for discussion. This is not an accepted Stellar proposal.** Every part may change.

## Summary

A contract says who to contact about a security problem by carrying up to three notes in the form that [SEP-46](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0046.md) defines.

## Keys

| Key | Required | Value | Valid | Invalid |
|---|---|---|---|---|
| `security_contact` | Yes | `mailto:` and one mail address, or an `https://` link | `mailto:security@example.org` | `security@example.org` |
| `security_policy` | No | An `https://` link to the rules for reports | `https://example.org/security` | `example.org/security` |
| `security_expires` | No | The last day on which the contact should be trusted | `2027-12-31` | `31/12/2027` |

## Rules for authors

1. Each key appears at most once.
2. A value has at most 256 bytes, all of them visible ASCII characters, without spaces.
3. A link names a plain host with a dot. User names and ports are not allowed, because they can make a link look as if it goes somewhere else.
4. A mail address has no extra fields such as `?subject=`.
5. Use an address that belongs to a team. The note is public and may stay readable forever.
6. A link can be updated without changing the contract, so prefer a link if the contract cannot be upgraded.

## Rules for readers

A reader gives exactly one of these answers:

| Answer | When |
|---|---|
| found | `security_contact` is valid, and the expiry day is absent, today or later |
| missing | None of the three keys is present |
| expired | Everything is valid, but the expiry day has passed. Show the contact with a warning |
| invalid | Anything else. Say what is wrong, and do not show the contact as usable |

A reader must treat every value as untrusted text, and must say that a contact is a claim by the author and not proof of identity.

[testdata/expected.json](../testdata/expected.json) lists files and the answer each must give. A reader that follows this draft passes all of them.

## Why this is needed

In December 2026 we read all contract code stored on the main network: 2,249 different pieces. None had a contact under any name. 88 had a `home_domain`, which matters for question 2 below. [The survey](../survey/README.md) can be repeated by anybody.

## Related proposals

- [SEP-46](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0046.md) defines how notes are stored. It leaves key names to other proposals.
- [SEP-55](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0055.md) (draft) defines `source_repo` for the source code and `home_domain` for the organisation's website. We use neither name for anything else, and we do not repeat them.
- [SEP-1](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0001.md) defines `stellar.toml`, which describes an organisation and not one contract.

## Open questions

1. Should several contacts be possible, and if so, how are they written?
2. When a contract has no `security_contact` but has a `home_domain`, should a reader look in that website's `security.txt`?
3. Should an expired contact be shown at all?
4. Should the draft recommend a longest expiry, such as one year?
