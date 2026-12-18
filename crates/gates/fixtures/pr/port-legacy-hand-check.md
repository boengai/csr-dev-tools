## What

Ports the Hash Generator, a transformer Tool.

## Live site comparison

Compared with the live site: hashing an empty input.

## Case mapping

| Case (what the live site does) | Test |
|---|---|
| md5 of an empty input | `md5_of_empty` |

## Rows added

Ceiling rows for hash_generator.

## Exemptions

None.

## Automated review

- Restated comment in lib.rs: fixed.

## Hand check

- [ ] Side by side with `main` in GPU Chrome, at desktop and phone width
- [ ] Read the diff: each new item is one I would have chosen
