use std::collections::HashMap;
use rand::Rng;

pub struct Chain {
    map: HashMap<String, Vec<String>>,
}

impl Chain {
    pub fn new() -> Chain {
        Chain {
            map: HashMap::new(),
        }
    }

    pub fn train(&mut self, text: &str) {
        let words = text.split_whitespace().collect::<Vec<_>>();
        if words.len() < 2 {
            return;
        }

        for i in 0..(words.len() - 1) {
            self.map
                .entry(words[i].to_string())
                .or_insert_with(Vec::new)
                .push(words[i + 1].to_string());
        }
    }

    pub fn generate(&self) -> String {
        if self.map.is_empty() {
            return String::from("The model is not trained yet.");
        }

        let mut rng = rand::thread_rng();
        let keys: Vec<&String> = self.map.keys().collect();
        let mut current_word = keys[rng.gen_range(0..keys.len())].clone();
        let mut result = current_word.clone();

        for _ in 0..20 { // Limit the length of the generated sentence
            if let Some(next_words) = self.map.get(&current_word) {
                if next_words.is_empty() {
                    break;
                }
                let next_word = &next_words[rng.gen_range(0..next_words.len())];
                result.push(' ');
                result.push_str(next_word);
                current_word = next_word.clone();
                if current_word.ends_with('.') || current_word.ends_with('?') || current_word.ends_with('!') {
                    break;
                }
            } else {
                break;
            }
        }
        result
    }
}
