use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TrieNode {
    children: HashMap<char, TrieNode>,
    pub symbol: Option<char>,
}

impl TrieNode {
    pub fn new() -> Self {
        TrieNode {
            children: HashMap::new(),
            symbol: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Trie {
    root: TrieNode,
}

impl Trie {
    pub fn new() -> Self {
        Trie {
            root: TrieNode::new(),
        }
    }

    // Fügt ein Wort und sein Symbol in die Trie ein
    pub fn insert(&mut self, word: &str, symbol: char) {
        let mut current_node = &mut self.root;
        for c in word.chars() {
            current_node = current_node.children.entry(c).or_insert_with(TrieNode::new);
        }
        current_node.symbol = Some(symbol);
    }

    // Sucht einen Knoten basierend auf einem Präfix
    pub fn search_for_prefix(&self, prefix: &str) -> Option<&TrieNode> {
        let mut current_node = &self.root;
        for c in prefix.chars() {
            match current_node.children.get(&c) {
                Some(node) => current_node = node,
                None => return None,
            }
        }
        Some(current_node)
    }

    // Sammelt alle Symbole (und Wörter) von einem gegebenen Knoten
    pub fn get_all_suggestions(&self, prefix: &str) -> Vec<(String, char)> {
        let mut suggestions = Vec::new();
        if let Some(node) = self.search_for_prefix(prefix) {
            self.collect_suggestions(prefix.to_string(), node, &mut suggestions);
        }
        suggestions
    }

    // Rekursive Hilfsfunktion zum Sammeln der Vorschläge
    fn collect_suggestions(&self, current_word: String, node: &TrieNode, suggestions: &mut Vec<(String, char)>) {
        if let Some(symbol) = node.symbol {
            suggestions.push((current_word.clone(), symbol));
        }

        for (c, child_node) in &node.children {
            let mut next_word = current_word.clone();
            next_word.push(*c);
            self.collect_suggestions(next_word, child_node, suggestions);
        }
    }
}
