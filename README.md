# ahocorasick

Finds thousands of words in one pass over a text, for Foundation programs, as Aho and Corasick described it. Use it
for filters, for highlighting, or to replace many names at once. It is written in Foundation alone.

- `New` prepares a `Finder` from a list of words and `NewBytes` one from any bytes. Letters from A to Z can count the
  same as small ones.
- The `Mode` tells what counts when words overlap: the `First` of the list, the `Longest`, or `All` of them.
- `FindText` and `Find` return each `Match`, with the word and the bytes where it starts and ends. `Each` gives them
  one by one and can stop early.
- `IsIn` tells whether some word is there.
- `Replace` puts other texts in place of the words.

The time grows with the text and not with the count of words. Words are found within others too: look at the
characters around a match when only whole words count.

## Use

```
dependency ahocorasick ^0.1.0 registry foundation
dependency vec ^0.1.3 registry foundation
```

```foundation
import ahocorasick
import vec

fn hide(message String, secrets vec.Vec<String>) String {
    const finder = ahocorasick.New(secrets, .Longest, false)
    var stars = vec.New<String>()
    secrets.Each(fn(at usize, secret String) void capture(&stars) {
        stars.Push("***")
    })
    finder.Replace(message, stars)
}
```

The tests compare 900 lists of words with the Rust crate [aho-corasick](https://crates.io/crates/aho-corasick).
`gen` prints them.

## License

MIT OR Apache-2.0.
