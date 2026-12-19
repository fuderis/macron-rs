> This file is generated automatically by the `forge` skill (`scan` tool). Do not edit it by hand: the next `scan` run overwrites it.

# Architecture of `macron`

- Root: `/home/fuderis/Projects/crates/macron`
- Files: 80
- Build systems: Rust (cargo)

## Cargo workspace

12 package(s).

| Crate | Version | Path | Description | Targets |
|---|---|---|---|---|
| `macron` | 0.8.2 | `.` | Comprehensive Rust macros toolkit for everyday development tasks. Includes convenient string formatt... | lib:macron |
| `macron-collections` | 0.1.6 | `crates/collections` | Creates a new instance of std collections: HashMap, HashSet, BTreeMap, BTreeSet, VecDeque, LinkedLis... | lib:macron_collections, test:test_collections |
| `macron-impl-display` | 0.5.0 | `crates/impl-display` | The implementation of trait Display | proc-macro:macron_impl_display, test:test_display |
| `macron-impl-error` | 0.1.3 | `crates/impl-error` | The implementation of trait Error | proc-macro:macron_impl_error, test:test_error |
| `macron-impl-from` | 0.3.0 | `crates/impl-from` | The implementation of trait From. | proc-macro:macron_impl_from, test:test_from |
| `macron-impl-into` | 0.3.0 | `crates/impl-into` | The implementation of trait Into. | proc-macro:macron_impl_into, test:test_into |
| `macron-input` | 0.1.1 | `crates/input` | Reads user input lines from the console | proc-macro:macron_input, test:test_input |
| `macron-inputln` | 0.1.1 | `crates/inputln` | Reads user input line from the console | proc-macro:macron_inputln, test:test_inputln |
| `macron-map` | 0.1.2 | `crates/map` | The key-value collection parser | proc-macro:macron_map, test:test_map |
| `macron-path` | 0.3.3 | `crates/path` | Creates a new instance of PathBuf | proc-macro:macron_path, test:test_path |
| `macron-regex` | 0.1.2 | `crates/regex` | Creates a new instance of Regex | lib:macron_regex, test:test_regex |
| `macron-str` | 0.1.1 | `crates/str` | Creates a new instance of String | proc-macro:macron_str, test:test_str |

### Dependencies between workspace crates

- `macron` -> macron-collections, macron-impl-display, macron-impl-error, macron-impl-from, macron-impl-into, macron-input, macron-inputln, macron-path, macron-regex, macron-str
- `macron-collections` -> macron-map

### `macron` 0.8.2

- Path: `.`
- Description: Comprehensive Rust macros toolkit for everyday development tasks. Includes convenient string formatting (str!), regex pattern matching (re!), streamlined collection creation, and custom derive macros for Display, Error, From, and Into traits. Boost your productivity with intuitive syntax and simplify your codebase while maintaining performance and safety. Perfect for both small projects and large-scale applications.
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs
- Targets:
  - `macron` [lib] `src/lib.rs`
- Features: `async` = [dep:async-recursion, dep:async-trait], `collections` = [dep:macron-collections], `derive` = [dep:macron-impl-display, dep:macron-impl-error, dep:macron-impl-from, dep:macron-impl-into], `full` = [path, string, regex, input, collections, derive, async], `input` = [dep:macron-input, dep:macron-inputln], `path` = [dep:macron-path], `regex` = [dep:macron-regex], `string` = [dep:macron-str]
- Dependencies (12): `macron-collections` ^0.1.6 (optional), `macron-impl-display` ^0.5.0 (optional), `macron-impl-error` ^0.1.3 (optional), `macron-impl-from` ^0.3.0 (optional), `macron-impl-into` ^0.3.0 (optional), `macron-input` ^0.1.0 (optional), `macron-inputln` ^0.1.1 (optional), `macron-path` ^0.3.3 (optional), `macron-regex` ^0.1.2 (optional), `macron-str` ^0.1.1 (optional), `async-recursion` ^1.1.1 (optional), `async-trait` ^0.1.91 (optional)

### `macron-collections` 0.1.6

- Path: `crates/collections`
- Description: Creates a new instance of std collections: HashMap, HashSet, BTreeMap, BTreeSet, VecDeque, LinkedList and BinaryHeap
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/collections
- Targets:
  - `macron_collections` [lib] `crates/collections/src/lib.rs`
  - `test_collections` [test] `crates/collections/tests/test_collections.rs`
- Dependencies (1): `macron-map` ^0.1.2

### `macron-impl-display` 0.5.0

- Path: `crates/impl-display`
- Description: The implementation of trait Display
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/impl-display
- Targets:
  - `macron_impl_display` [proc-macro] `crates/impl-display/src/lib.rs`
  - `test_display` [test] `crates/impl-display/tests/test_display.rs`
- Dependencies (4): `heck` ^0.5.0, `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-impl-error` 0.1.3

- Path: `crates/impl-error`
- Description: The implementation of trait Error
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/impl-error
- Targets:
  - `macron_impl_error` [proc-macro] `crates/impl-error/src/lib.rs`
  - `test_error` [test] `crates/impl-error/tests/test_error.rs`
- Dependencies (2): `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-impl-from` 0.3.0

- Path: `crates/impl-from`
- Description: The implementation of trait From.
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/impl-from
- Targets:
  - `macron_impl_from` [proc-macro] `crates/impl-from/src/lib.rs`
  - `test_from` [test] `crates/impl-from/tests/test_from.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-impl-into` 0.3.0

- Path: `crates/impl-into`
- Description: The implementation of trait Into.
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/impl-into
- Targets:
  - `macron_impl_into` [proc-macro] `crates/impl-into/src/lib.rs`
  - `test_into` [test] `crates/impl-into/tests/test_into.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-input` 0.1.1

- Path: `crates/input`
- Description: Reads user input lines from the console
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/input
- Targets:
  - `macron_input` [proc-macro] `crates/input/src/lib.rs`
  - `test_input` [test] `crates/input/tests/test_input.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-inputln` 0.1.1

- Path: `crates/inputln`
- Description: Reads user input line from the console
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/inputln
- Targets:
  - `macron_inputln` [proc-macro] `crates/inputln/src/lib.rs`
  - `test_inputln` [test] `crates/inputln/tests/test_inputln.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-map` 0.1.2

- Path: `crates/map`
- Description: The key-value collection parser
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/map
- Targets:
  - `macron_map` [proc-macro] `crates/map/src/lib.rs`
  - `test_map` [test] `crates/map/tests/test_map.rs`
- Dependencies (2): `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-path` 0.3.3

- Path: `crates/path`
- Description: Creates a new instance of PathBuf
- Info: edition 2024, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/path
- Targets:
  - `macron_path` [proc-macro] `crates/path/src/lib.rs`
  - `test_path` [test] `crates/path/tests/test_path.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

### `macron-regex` 0.1.2

- Path: `crates/regex`
- Description: Creates a new instance of Regex
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/input
- Targets:
  - `macron_regex` [lib] `crates/regex/src/lib.rs`
  - `test_regex` [test] `crates/regex/tests/test_regex.rs`
- Features: `regex` = [dep:regex]
- Dependencies (1): `regex` ^1.12.3 (optional)

### `macron-str` 0.1.1

- Path: `crates/str`
- Description: Creates a new instance of String
- Info: edition 2021, license MIT
- Repository: https://github.com/fuderis/macron-rs/tree/main/crates/str
- Targets:
  - `macron_str` [proc-macro] `crates/str/src/lib.rs`
  - `test_str` [test] `crates/str/tests/test_str.rs`
- Dependencies (3): `proc-macro2` ^1.0.95, `quote` ^1.0.39, `syn` ^2.0.100 (features parsing+full)

## File tree

Descriptions are the first lines of the `//!` comments (0 of 31 Rust files have one).

```text
macron/
├── crates/
│   ├── collections/
│   │   ├── src/
│   │   │   ├── binary_heap.rs
│   │   │   ├── btree_map.rs
│   │   │   ├── btree_set.rs
│   │   │   ├── hash_map.rs
│   │   │   ├── hash_set.rs
│   │   │   ├── lib.rs
│   │   │   ├── linked_list.rs
│   │   │   └── vec_deque.rs
│   │   ├── tests/
│   │   │   └── test_collections.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── impl-display/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_display.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── impl-error/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_error.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── impl-from/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_from.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── impl-into/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_into.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── input/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_input.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── inputln/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_inputln.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── map/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_map.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── path/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_path.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   ├── regex/
│   │   ├── src/
│   │   │   └── lib.rs
│   │   ├── tests/
│   │   │   └── test_regex.rs
│   │   ├── Cargo.toml
│   │   ├── LICENSE.md
│   │   └── README.md
│   └── str/
│       ├── src/
│       │   └── lib.rs
│       ├── tests/
│       │   └── test_str.rs
│       ├── Cargo.toml
│       ├── LICENSE.md
│       └── README.md
├── src/
│   ├── extra.rs
│   └── lib.rs
├── Cargo.toml
├── LICENSE.md
└── README.md
```
