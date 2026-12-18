# jmail

`jmail` is a terminal client for [jmail.world](https://jmail.world), the searchable archive of Jeffrey Epstein's released emails, documents, photos, flight logs, Amazon orders, and iMessages.

## Install

```sh
cargo install --locked --path .
```

## Usage

```sh
jmail search "cream cheese" --limit 5
jmail search weezer --source all --after 2005-01-01 --before 2011-12-31
jmail thread EFTA01797046
jmail people epstein
jmail person elon-musk
jmail stats

jmail photos "plane"
jmail photo EFTA00000050-0.png -o photo.png

jmail docs --limit 5
jmail docs --new --limit 5
jmail docs "flight logs"

jmail ask "flight logs discussion"
jmail flights "Palm Beach" --limit 10
jmail passengers
jmail jamazon "oxygen concentrator"

jmail messages
jmail messages elon-musk
jmail messages --search "film on the island"
jmail messages --starred

jmail topics
jmail topic massage-arrangements --page 1 --limit 20

jmail attachments 4b1b4dc8cf38b3c64b1d657da8f5ac8c
jmail attachment ded91353a5efcf5cfb50eb26f6d977cc -o report.doc
```

### Commands

| Command | Description |
|---|---|
| `search` | Search emails by keyword; filter by account (`--source all\|gmail\|yahoo`) and date range (`--after`, `--before`) |
| `thread` | Print a full email thread with recipients and attachment counts |
| `people` | Search contacts |
| `person` | Browse emails from a person slug |
| `stats` | Show archive counts |
| `photos` / `photo` | Search/list photos or download one |
| `docs` | List or search JDrive documents (`--new` for the newest release) |
| `ask` | Semantic search across emails, documents, and photos |
| `flights` / `passengers` | Search flight logs or show top passengers |
| `jamazon` | Search Amazon orders extracted from receipts |
| `messages` | List/read iMessage conversations, search message text, or list starred messages |
| `topics` / `topic` | Browse the taxonomy categories and the email threads classified under each topic |
| `attachments` / `attachment` | List attachments in a thread or download one |

## Notes

- Data comes from jmail.world's public endpoints; no API key is required.
- `jmail topic` accepts the IDs printed by `jmail topics` (including subtopic IDs).
- `jmail attachments` reads the thread, finds messages with attachments, and lists their attachment IDs, filenames, types, and sizes.
- Flight, passenger, and Jamazon queries use Next.js server-action IDs embedded in jmail.world's client bundles. If those endpoints change after a site deploy, refresh the `ACTION_*` constants in `src/api.rs`.

## License

MIT
