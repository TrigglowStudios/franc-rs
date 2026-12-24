# franc for Rust

Detects the language of a text. A port of the JavaScript library
[franc](https://github.com/wooorm/franc) that **gives the same answers**: use it when you move a
service from Node.js to Rust, or when both have to agree.

- 82 languages, or 187, or 414: the same models as `franc-min`, `franc` and `franc-all`.
- No dependencies, no unsafe code, no files to load.
- Checked against the JavaScript library with more than a thousand texts, in every language it knows.

## Install

```toml
[dependencies]
franc = { git = "https://github.com/TrigglowStudios/franc-rs" }
```

## Use

```rust
let text = "Todos los seres humanos nacen libres e iguales en dignidad y derechos";
assert_eq!(franc::detect(text), Some("spa"));

// Too short, or without letters.
assert_eq!(franc::detect("gg 123"), None);
```

Languages are [ISO 639-3](https://iso639-3.sil.org/code_tables/639/data) codes. `None` is what the
JavaScript library calls `und`.

The longer the text, the better the guess. A few words are easily taken for a related language, so
if you know which ones are possible, say so:

```rust
use franc::Detector;

let detector = Detector::new().only(["spa", "eng", "por"]).min_length(3);
assert_eq!(detector.detect("o que você quer"), Some("por"));
```

`detect_all` gives every candidate with its score, from 1 down.

## More languages

| Feature | `Languages` | JavaScript package | Languages | Adds to your binary |
| --- | --- | --- | --- | --- |
| (always) | `Min` | `franc-min` 6.2.0 | 82, with 8 million speakers or more | 103 KB |
| `common` | `Common` | `franc` 6.2.0 | 187, with a million speakers or more | 235 KB |
| `all` | `All` | `franc-all` 7.2.0 | 414 | 540 KB |

```rust,ignore
use franc::{Detector, Languages};

let detector = Detector::new().languages(Languages::All);
```

## From JavaScript

| JavaScript | Rust |
| --- | --- |
| `franc(text)` | `franc::detect(text)` |
| `francAll(text)` | `Detector::new().detect_all(text)` |
| `{ only: ['spa'] }` | `.only(["spa"])` |
| `{ ignore: ['spa'] }` | `.ignore(["spa"])` |
| `{ minLength: 3 }` | `.min_length(3)` |
| `'und'` | `None`, or an empty list |

## Work on it

`cargo test --all-features` compares it with the answers saved in `tests/cases.json`. To update the
models, change the versions in `tools/package.json` and run, in `tools`:

```sh
npm install
npm run generate
```

## License

MIT. The models and the method are from [franc](https://github.com/wooorm/franc), by Titus Wormer,
which derives from the Perl and Python language guessers of Maciej Ceglowski, Jacob R. Rideout and
Kent S. Johnson. See [LICENSE](LICENSE).
