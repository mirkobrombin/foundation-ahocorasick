//! Prints random words and texts with what the crate aho-corasick finds: the
//! mode, whether capitals count, the words, the text, and each place as word,
//! start and end.

use aho_corasick::{AhoCorasick, MatchKind};

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % limit as u64) as usize
    }

    fn word(&mut self, letters: usize, size: usize) -> String {
        (0..size).map(|_| ["a", "b", "A", "é", "c"][self.below(letters)]).collect()
    }
}

fn main() {
    let mut random = Random(88172645463325252);
    for turn in 0..900 {
        let letters = 2 + random.below(4);
        let words: Vec<String> = (0..1 + random.below(7))
            .map(|_| {
                let size = 1 + random.below(5);
                random.word(letters, size)
            })
            .collect();
        let size = random.below(30);
        let text = format!("x{}", random.word(letters, size));
        let (name, kind) = [
            ("first", MatchKind::LeftmostFirst),
            ("longest", MatchKind::LeftmostLongest),
            ("all", MatchKind::Standard),
        ][turn % 3];
        let loose = random.below(3) == 0;
        let machine = AhoCorasick::builder()
            .match_kind(kind)
            .ascii_case_insensitive(loose)
            .build(&words)
            .unwrap();
        let mut found: Vec<_> = if name == "all" {
            machine.find_overlapping_iter(&text).collect()
        } else {
            machine.find_iter(&text).collect()
        };
        if name == "all" {
            found.sort_by_key(|one| (one.end(), one.start(), one.pattern()));
        }
        let places: Vec<String> = found
            .iter()
            .map(|one| format!("{}:{}:{}", one.pattern().as_u32(), one.start(), one.end()))
            .collect();
        println!("{} {} {} {} {}", name, if loose { "loose" } else { "exact" }, words.join(","), text, places.join(",") + ";");
    }
}
