# field-splitter

Split delimited records without a CSV dependency. Quoted fields may contain the delimiter, newlines, and doubled quotes.

```sh
cargo run --bin fsplit -- rows.csv --delim ,
```

Input:

```csv
id,name,note
1,"ada, lovelace","said ""hello"""
```

Output is one record per line with tab-separated fields; tabs and newlines inside fields are escaped. Run `cargo test`.
