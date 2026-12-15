//! A small SentencePiece unigram tokenizer: reads the pieces and scores from a `.spm` file
//! (protobuf `ModelProto`) and splits text with Viterbi, as Marian's source.spm expects.
use std::collections::HashMap;

/// Word-start mark used by SentencePiece in place of a space.
pub const SPACE: char = '▁';

pub struct Spm {
    /// piece -> score, only pieces that can appear in text
    scores: HashMap<String, f32>,
    /// longest piece, in chars
    max_len: usize,
    unk_score: f32,
}

// ---- minimal protobuf reading ----

fn varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *b.get(*i)?;
        *i += 1;
        v |= ((byte & 0x7f) as u64) << shift;
        if byte & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// Calls `f(field, wire_type, bytes_or_value)` for every field of one message.
fn fields(b: &[u8], mut f: impl FnMut(u64, Field)) -> Option<()> {
    let mut i = 0;
    while i < b.len() {
        let key = varint(b, &mut i)?;
        let (num, wire) = (key >> 3, key & 7);
        match wire {
            0 => f(num, Field::Int(varint(b, &mut i)?)),
            1 => {
                i += 8;
            }
            2 => {
                let len = varint(b, &mut i)? as usize;
                let data = b.get(i..i + len)?;
                i += len;
                f(num, Field::Bytes(data));
            }
            5 => {
                let data = b.get(i..i + 4)?;
                i += 4;
                f(num, Field::F32(f32::from_le_bytes([data[0], data[1], data[2], data[3]])));
            }
            _ => return None,
        }
    }
    Some(())
}

enum Field<'a> {
    Int(u64),
    F32(f32),
    Bytes(&'a [u8]),
}

const NORMAL: u64 = 1;
const USER_DEFINED: u64 = 4;

impl Spm {
    pub fn from_bytes(b: &[u8]) -> Result<Spm, String> {
        let mut pieces: Vec<(String, f32, u64)> = vec![];
        let mut bad = false;
        fields(b, |num, field| {
            // ModelProto.pieces = 1
            if num != 1 {
                return;
            }
            let Field::Bytes(msg) = field else { return };
            let (mut piece, mut score, mut kind) = (None, 0.0f32, NORMAL);
            let ok = fields(msg, |n, f| match (n, f) {
                (1, Field::Bytes(s)) => piece = std::str::from_utf8(s).ok().map(str::to_string),
                (2, Field::F32(v)) => score = v,
                (3, Field::Int(v)) => kind = v,
                _ => {}
            });
            match (ok, piece) {
                (Some(()), Some(p)) => pieces.push((p, score, kind)),
                _ => bad = true,
            }
        })
        .ok_or("словарь перевода повреждён")?;
        if bad || pieces.is_empty() {
            return Err("словарь перевода повреждён".into());
        }
        Ok(Spm::from_pieces(pieces))
    }

    fn from_pieces(pieces: Vec<(String, f32, u64)>) -> Spm {
        let min = pieces
            .iter()
            .map(|p| p.1)
            .fold(f32::INFINITY, f32::min);
        let scores: HashMap<String, f32> = pieces
            .into_iter()
            .filter(|(_, _, k)| *k == NORMAL || *k == USER_DEFINED)
            .map(|(p, s, _)| (p, s))
            .collect();
        let max_len = scores.keys().map(|k| k.chars().count()).max().unwrap_or(1);
        Spm {
            scores,
            max_len,
            unk_score: min - 10.0,
        }
    }

    /// Text as SentencePiece sees it: collapsed spaces, each word starting with ▁.
    pub fn normalize(text: &str) -> String {
        let mut out = String::new();
        for w in text.split_whitespace() {
            out.push(SPACE);
            out.push_str(w);
        }
        out
    }

    /// Splits text into pieces with the best total score. Characters no piece covers become
    /// one "unknown" piece each run (the caller maps it to `<unk>`).
    pub fn encode(&self, text: &str) -> Vec<String> {
        let norm = Spm::normalize(text);
        let chars: Vec<char> = norm.chars().collect();
        let n = chars.len();
        // best[i]: best score of chars[..i] and where its last piece starts
        let mut best: Vec<(f32, usize, bool)> = vec![(f32::NEG_INFINITY, 0, false); n + 1];
        best[0].0 = 0.0;
        let mut buf = String::new();
        for start in 0..n {
            let base = best[start].0;
            if base == f32::NEG_INFINITY {
                continue;
            }
            buf.clear();
            let mut found = false;
            for end in start + 1..=(start + self.max_len).min(n) {
                buf.push(chars[end - 1]);
                if let Some(s) = self.scores.get(buf.as_str()) {
                    found = true;
                    if base + s > best[end].0 {
                        best[end] = (base + s, start, false);
                    }
                }
            }
            // a single unknown character is always possible
            if !found && base + self.unk_score > best[start + 1].0 {
                best[start + 1] = (base + self.unk_score, start, true);
            }
        }
        let mut out: Vec<(String, bool)> = vec![];
        let mut end = n;
        while end > 0 {
            let (_, start, unk) = best[end];
            out.push((chars[start..end].iter().collect(), unk));
            end = start;
        }
        out.reverse();
        // neighbouring unknown characters make one unknown piece
        let mut merged: Vec<String> = vec![];
        let mut prev_unk = false;
        for (p, unk) in out {
            if unk && prev_unk {
                if let Some(last) = merged.last_mut() {
                    last.push_str(&p);
                }
            } else {
                merged.push(p);
            }
            prev_unk = unk;
        }
        merged
    }
}

/// Pieces back to text: ▁ becomes a space.
pub fn detokenize<'a>(pieces: impl IntoIterator<Item = &'a str>) -> String {
    let mut s = String::new();
    for p in pieces {
        s.push_str(p);
    }
    s.replace(SPACE, " ").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toy() -> Spm {
        let p = |s: &str, sc: f32| (s.to_string(), sc, NORMAL);
        Spm::from_pieces(vec![
            ("<unk>".into(), 0.0, 2),
            ("</s>".into(), 0.0, 3),
            p("▁", -2.0),
            p("▁hello", -1.0),
            p("▁hel", -1.5),
            p("lo", -1.5),
            p("▁world", -1.0),
            p("▁wor", -3.0),
            p("ld", -3.0),
            p(",", -1.0),
            p("h", -4.0),
            p("e", -4.0),
            p("l", -4.0),
            p("o", -4.0),
        ])
    }

    #[test]
    fn normalizes_spaces() {
        assert_eq!(Spm::normalize("  hello \n world "), "▁hello▁world");
        assert_eq!(Spm::normalize(""), "");
    }

    #[test]
    fn picks_best_split() {
        assert_eq!(toy().encode("hello world"), vec!["▁hello", "▁world"]);
        assert_eq!(toy().encode("hello, world"), vec!["▁hello", ",", "▁world"]);
    }

    #[test]
    fn unknown_chars_merge() {
        assert_eq!(toy().encode("hello ЖЖ"), vec!["▁hello", "▁", "ЖЖ"]);
    }

    #[test]
    fn detokenizes() {
        assert_eq!(detokenize(["▁При", "вет", ",", "▁мир"]), "Привет, мир");
    }

    #[test]
    fn reads_protobuf() {
        // ModelProto { pieces: [{piece:"▁a", score:-1.0, type:1}, {piece:"<unk>", type:2}] }
        let piece = |s: &str, score: f32, kind: u8| {
            let mut m = vec![0x0a, s.len() as u8];
            m.extend(s.as_bytes());
            m.push(0x15);
            m.extend(score.to_le_bytes());
            m.extend([0x18, kind]);
            let mut out = vec![0x0a, m.len() as u8];
            out.extend(m);
            out
        };
        let mut b = piece("▁a", -1.0, 1);
        b.extend(piece("<unk>", 0.0, 2));
        // an unrelated field (trainer spec) is skipped
        b.extend([0x12, 0x02, 0x08, 0x01]);
        let spm = Spm::from_bytes(&b).unwrap();
        assert_eq!(spm.encode("a a"), vec!["▁a", "▁a"]);
        assert!(Spm::from_bytes(&[0x0a, 0x50]).is_err());
    }
}
