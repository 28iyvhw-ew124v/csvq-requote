# csvq-requote

Reads a CSV file, parses every field, and writes the records back with RFC
4180 quoting decided from scratch. Useful when a spreadsheet export mixes bare
quotes, stray CRLF, and fields that only sometimes need quotes.

## Quick start

```sh
cargo build --release
./target/release/csvq rows.csv --out fixed.csv
```

The input is left untouched; the rewritten document goes to `--out` or stdout.

## Flags

| Flag | Default | Meaning |
| --- | --- | --- |
| `<input.csv>` | required | UTF-8 source document |
| `--out <path>` | stdout | destination file |
| `--lf` | off | write LF separators instead of CRLF |
| `--strict` | off | fail on a bare quote in an unquoted field |
| `-h`, `--help` | | print usage and exit |
| `-V`, `--version` | | print the crate version |

`--out=<path>` works too, for people who like that shape.

## Sample

```text
$ cat rows.csv
host,note
ns1,"ttl 300, cached"
ns2, plain

$ csvq rows.csv --lf
host,note
ns1,"ttl 300, cached"
ns2," plain"
```

Without `--lf` the same run writes CRLF between records.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | document rewritten |
| 1 | read or write failure |
| 2 | bad command line |
| 3 | malformed CSV |

## How it works

`parse` walks the document once, tracking whether it is inside a quoted field.
`requote` then re-encodes each value: commas, quotes, CR, LF, and leading or
trailing spaces trigger quoting, and embedded quotes are doubled. Records are
joined with the requested line ending and the file ends with a separator.

## Tests

```sh
cargo test
```

Coverage includes doubled quotes, embedded newlines, CR-only separators,
strict mode errors, and trailing empty fields.
