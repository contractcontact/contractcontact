# Survey: how many contracts say who to contact?

**None.** On 25 December 2026 (ledger 66,188,223) Stellar's main network held 73,035 contracts. We read all 2,249 different pieces of code that the network stores; 1,787 of them are in use. None has a `security_contact`, and none has a note with "contact" or "email" in its name.

| What the code says | Different codes | Share |
|---|---|---|
| Any contact note | 0 | 0% |
| `source_repo`, where the source is | 227 | 10.1% |
| `home_domain`, the project's website | 88 | 3.9% |
| Everything stored | 2,249 | 100% |

So at least 86% of the code names neither its source nor a website. Some of it has a copyright line or a project name, which can help a person search but does not say where to write. The full numbers are in [results/2026-12-25.json](results/2026-12-25.json).

`security_contact` is our own draft and nobody was asked to use it yet, so a zero for that name is no surprise. The finding is that no other name is in use either.

## Repeat it

```bash
survey/run.sh
```

It needs `cargo`, `curl`, `gunzip`, `jq` and `sha256sum`, and no account. The state of the network has moved on since, so your numbers will be a little different. [GitHub repeats it every Monday](https://github.com/contractcontact/contractcontact/actions/workflows/survey.yml).

## Where the numbers come from

Stellar publishes the whole state of the network in a history archive, as files called buckets. The survey reads every one, so this is a full count and not a sample.

- The name of each file is the hash of its content. A file that was changed or cut off on the way is refused.
- Many contracts share one code. Each code counts once, and contracts are counted apart.
- A value that the survey does not know stops it. A wrong total that looks right would be worse than none.
- Finished files are remembered, so a survey that was stopped goes on where it was.

## What it cannot see

- **Archived contracts.** The network moves entries that nobody has paid to keep into another store. Those are not counted. `archived_code` is the number of contracts that remain while their code has moved.
- **Contacts outside the contract**, such as on a website, or in `stellar.toml` of the `home_domain`.
- **A contact inside the text of another note**, such as a mail address in a description. We look at the names of notes.
- **Who is behind the archive.** It is run by the Stellar Development Foundation. Set `ARCHIVE` to use another one.

## Totals only

The result never names a contract, and a test proves it. A list of contracts without a contact would help an attacker more than anybody else. The files in `survey/work` do hold contract IDs, all of them public, and stay on the computer that ran the survey.
