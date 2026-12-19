//! Armenian word dictionary stored as a trie with frequencies.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Default, Clone)]
struct Node {
    /// Sorted by char for binary search.
    children: Vec<(char, u32)>,
    /// Word frequency if a word ends here, else 0.
    freq: u32,
    /// Highest frequency of any word in this subtree (for completion search).
    best: u32,
}

#[derive(Debug, Clone)]
pub struct Dictionary {
    nodes: Vec<Node>,
    words: usize,
}

/// Handle to a trie position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(u32);

impl Default for Dictionary {
    fn default() -> Self {
        Self { nodes: vec![Node::default()], words: 0 }
    }
}

impl Dictionary {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse `word<TAB or space>count` lines. Lines starting with `#` are ignored.
    pub fn from_tsv(text: &str) -> Self {
        let mut d = Self::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut it = line.split(|c: char| c == '\t' || c == ' ');
            let word = it.next().unwrap_or("");
            let freq = it.next().and_then(|f| f.trim().parse().ok()).unwrap_or(1);
            d.insert(word, freq);
        }
        d.finish();
        d
    }

    /// Insert a word. Call [`finish`](Self::finish) after the last insert.
    pub fn insert(&mut self, word: &str, freq: u32) {
        if word.is_empty() {
            return;
        }
        let mut cur = 0u32;
        for c in word.chars() {
            cur = match self.child_idx(cur, c) {
                Ok(i) => self.nodes[cur as usize].children[i].1,
                Err(i) => {
                    let id = self.nodes.len() as u32;
                    self.nodes.push(Node::default());
                    self.nodes[cur as usize].children.insert(i, (c, id));
                    id
                }
            };
        }
        let n = &mut self.nodes[cur as usize];
        if n.freq == 0 {
            self.words += 1;
        }
        n.freq = n.freq.saturating_add(freq.max(1));
    }

    /// Recompute subtree maxima. Children always have larger ids than their
    /// parent, so a reverse sweep is a valid post-order.
    pub fn finish(&mut self) {
        for i in (0..self.nodes.len()).rev() {
            let mut best = self.nodes[i].freq;
            for &(_, c) in &self.nodes[i].children {
                best = best.max(self.nodes[c as usize].best);
            }
            self.nodes[i].best = best;
        }
    }

    pub fn len(&self) -> usize {
        self.words
    }

    pub fn is_empty(&self) -> bool {
        self.words == 0
    }

    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    fn child_idx(&self, node: u32, c: char) -> Result<usize, usize> {
        self.nodes[node as usize].children.binary_search_by(|&(k, _)| k.cmp(&c))
    }

    pub fn step(&self, node: NodeId, c: char) -> Option<NodeId> {
        self.child_idx(node.0, c)
            .ok()
            .map(|i| NodeId(self.nodes[node.0 as usize].children[i].1))
    }

    pub fn step_str(&self, mut node: NodeId, s: &str) -> Option<NodeId> {
        for c in s.chars() {
            node = self.step(node, c)?;
        }
        Some(node)
    }

    /// Frequency of the word ending at `node`, 0 if none.
    pub fn freq_at(&self, node: NodeId) -> u32 {
        self.nodes[node.0 as usize].freq
    }

    pub fn freq(&self, word: &str) -> u32 {
        self.step_str(self.root(), word).map_or(0, |n| self.freq_at(n))
    }

    /// Up to `k` most frequent words strictly extending the prefix at `node`,
    /// as (suffix, freq), best first.
    pub fn completions(&self, node: NodeId, k: usize) -> Vec<(String, u32)> {
        #[derive(PartialEq, Eq)]
        struct Item {
            prio: u32,
            node: u32,
            suffix: String,
            is_word: bool,
        }
        impl Ord for Item {
            fn cmp(&self, o: &Self) -> Ordering {
                self.prio.cmp(&o.prio).then_with(|| o.suffix.len().cmp(&self.suffix.len()))
            }
        }
        impl PartialOrd for Item {
            fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
                Some(self.cmp(o))
            }
        }

        let mut out = Vec::new();
        let mut heap = BinaryHeap::new();
        for &(c, child) in &self.nodes[node.0 as usize].children {
            heap.push(Item {
                prio: self.nodes[child as usize].best,
                node: child,
                suffix: c.to_string(),
                is_word: false,
            });
        }
        while let Some(it) = heap.pop() {
            if out.len() >= k {
                break;
            }
            if it.is_word {
                out.push((it.suffix, it.prio));
                continue;
            }
            let n = &self.nodes[it.node as usize];
            if n.freq > 0 {
                heap.push(Item { prio: n.freq, node: it.node, suffix: it.suffix.clone(), is_word: true });
            }
            for &(c, child) in &n.children {
                let mut s = it.suffix.clone();
                s.push(c);
                heap.push(Item { prio: self.nodes[child as usize].best, node: child, suffix: s, is_word: false });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trie_basics() {
        let d = Dictionary::from_tsv("կա 10\nկատու 5\nկատվի 7\n# comment\nչկա 3");
        assert_eq!(d.len(), 4);
        assert_eq!(d.freq("կա"), 10);
        assert_eq!(d.freq("կ"), 0);
        let n = d.step_str(d.root(), "կատ").unwrap();
        let c = d.completions(n, 5);
        assert_eq!(c, vec![("վի".to_string(), 7), ("ու".to_string(), 5)]);
    }
}
