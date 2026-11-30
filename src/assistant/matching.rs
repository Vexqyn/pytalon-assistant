//! A faithful port of Python's `difflib.SequenceMatcher` (the parts Pytalon
//! uses) and `difflib.get_close_matches`.
//!
//! The scores gate real behaviour (topic matching, answer validation), so this
//! follows CPython's algorithm line for line, including the automatic junk
//! heuristic for sequences of 200 elements or more.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Match {
    pub a: usize,
    pub b: usize,
    pub size: usize,
}

pub struct SequenceMatcher {
    a: Vec<char>,
    b: Vec<char>,
    b2j: HashMap<char, Vec<usize>>,
    bjunk: HashSet<char>,
    bpopular: HashSet<char>,
    matching_blocks: Option<Vec<Match>>,
}

impl SequenceMatcher {
    pub fn new(a: &str, b: &str) -> Self {
        let mut matcher = SequenceMatcher {
            a: a.chars().collect(),
            b: b.chars().collect(),
            b2j: HashMap::new(),
            bjunk: HashSet::new(),
            bpopular: HashSet::new(),
            matching_blocks: None,
        };
        matcher.set_seq2(b);
        matcher.set_seq1(a);
        matcher
    }

    fn set_seq1(&mut self, a: &str) {
        self.a = a.chars().collect();
        self.matching_blocks = None;
    }

    fn set_seq2(&mut self, b: &str) {
        self.b = b.chars().collect();
        self.matching_blocks = None;
        self.b2j.clear();
        self.bjunk.clear();
        self.bpopular.clear();

        for (index, ch) in self.b.iter().enumerate() {
            self.b2j.entry(*ch).or_default().push(index);
        }

        // Automatic junk heuristic, same rule as CPython.
        let n = self.b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            let mut popular = Vec::new();
            for (ch, indexes) in self.b2j.iter() {
                if indexes.len() > ntest {
                    popular.push(*ch);
                }
            }
            for ch in popular {
                self.bpopular.insert(ch);
                self.bjunk.insert(ch);
                self.b2j.remove(&ch);
            }
        }
    }

    fn find_longest_match(&self, alo: usize, ahi: usize, blo: usize, bhi: usize) -> Match {
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut j2len: HashMap<usize, usize> = HashMap::new();

        for i in alo..ahi {
            let mut newj2len: HashMap<usize, usize> = HashMap::new();
            if let Some(indexes) = self.b2j.get(&self.a[i]) {
                for &j in indexes {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j2len.get(&j.wrapping_sub(1)).copied().unwrap_or(0) + 1;
                    newj2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = newj2len;
        }

        while besti > alo
            && bestj > blo
            && !self.bjunk.contains(&self.b[bestj - 1])
            && self.a[besti - 1] == self.b[bestj - 1]
        {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && !self.bjunk.contains(&self.b[bestj + bestsize])
            && self.a[besti + bestsize] == self.b[bestj + bestsize]
        {
            bestsize += 1;
        }
        while besti > alo
            && bestj > blo
            && self.bjunk.contains(&self.b[bestj - 1])
            && self.a[besti - 1] == self.b[bestj - 1]
        {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi
            && bestj + bestsize < bhi
            && self.bjunk.contains(&self.b[bestj + bestsize])
            && self.a[besti + bestsize] == self.b[bestj + bestsize]
        {
            bestsize += 1;
        }

        Match {
            a: besti,
            b: bestj,
            size: bestsize,
        }
    }

    fn get_matching_blocks(&mut self) -> Vec<Match> {
        if let Some(blocks) = &self.matching_blocks {
            return blocks.clone();
        }
        let (la, lb) = (self.a.len(), self.b.len());
        let mut queue = vec![(0usize, la, 0usize, lb)];
        let mut blocks: Vec<Match> = Vec::new();

        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let m = self.find_longest_match(alo, ahi, blo, bhi);
            if m.size > 0 {
                blocks.push(m);
                if alo < m.a && blo < m.b {
                    queue.push((alo, m.a, blo, m.b));
                }
                if m.a + m.size < ahi && m.b + m.size < bhi {
                    queue.push((m.a + m.size, ahi, m.b + m.size, bhi));
                }
            }
        }

        blocks.sort_by_key(|block| (block.a, block.b, block.size));
        blocks.push(Match {
            a: la,
            b: lb,
            size: 0,
        });
        self.matching_blocks = Some(blocks.clone());
        blocks
    }

    pub fn ratio(&mut self) -> f64 {
        let total = self.a.len() + self.b.len();
        if total == 0 {
            return 1.0;
        }
        let matches: usize = self.get_matching_blocks().iter().map(|m| m.size).sum();
        2.0 * matches as f64 / total as f64
    }

    fn real_quick_ratio(&self) -> f64 {
        let (la, lb) = (self.a.len(), self.b.len());
        let total = la + lb;
        if total == 0 {
            return 1.0;
        }
        2.0 * la.min(lb) as f64 / total as f64
    }

    fn quick_ratio(&mut self) -> f64 {
        if self.matching_blocks.is_some() {
            return self.ratio();
        }
        let (la, lb) = (self.a.len(), self.b.len());
        if la == 0 || lb == 0 {
            return if la == 0 && lb == 0 { 1.0 } else { 0.0 };
        }
        let mut available: HashSet<usize> = HashSet::new();
        let mut matches = 0usize;
        for ch in &self.a {
            if let Some(indexes) = self.b2j.get(ch) {
                for &j in indexes {
                    if available.insert(j) {
                        matches += 1;
                        break;
                    }
                }
            }
        }
        2.0 * matches as f64 / (la + lb) as f64
    }

    pub fn set_seq1_for(&mut self, a: &str) {
        self.set_seq1(a);
    }
}

/// Python's `difflib.SequenceMatcher(None, a, b).ratio()`.
pub fn ratio(a: &str, b: &str) -> f64 {
    SequenceMatcher::new(a, b).ratio()
}

/// Python's `difflib.get_close_matches`.
pub fn get_close_matches(word: &str, possibilities: &[&str], n: usize, cutoff: f64) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let mut matcher = SequenceMatcher::new("", word);
    let mut scored: Vec<(f64, String)> = Vec::new();

    for candidate in possibilities {
        matcher.set_seq1_for(candidate);
        if matcher.real_quick_ratio() >= cutoff
            && matcher.quick_ratio() >= cutoff
            && matcher.ratio() >= cutoff
        {
            let score = matcher.ratio();
            scored.push((score, (*candidate).to_string()));
        }
    }

    scored.sort_by(|x, y| {
        y.0.partial_cmp(&x.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| y.1.cmp(&x.1))
    });
    scored.into_iter().take(n).map(|(_, text)| text).collect()
}
