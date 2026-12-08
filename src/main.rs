use std::{fs, io};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufWriter, Write};
use serde::{Serialize, Deserialize};

const RAW_WORD_FILE_NAME: &str = "common_words_50k.txt";
const FEWEST_BIG_WORDS: usize = 2;
const MOST_BIG_WORDS: usize = 10;
const BIG_WORD_FILE_NAME: &str = "compound_words.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SubWord {
    word: String,
    words: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Entry {
    sub_words: Vec<SubWord>,
}
fn find_big_words(raw_words: &BTreeSet<String>, sub_word: &str) -> Vec<String> {
    let mut results: Vec<String> = Vec::new();
    if sub_word.len() < 2 {
        return results;
    }
    // Look for all words containing the sub_word as a prefix or suffix and the remaining part of the word must be a valid word as well
    for word in raw_words {
        if sub_word.len() < word.len() && raw_words.contains(word) {
            if word.starts_with(sub_word) {
                let suffix = word.strip_prefix(sub_word).unwrap();
                if suffix.len() > 1 && raw_words.contains(suffix) {
                    let hit = format!("-{}", suffix);
                    results.push(hit);
                }
            } else if word.ends_with(sub_word) {
                let prefix = word.strip_suffix(sub_word).unwrap();
                if prefix.len() > 1 && raw_words.contains(prefix) {
                    let hit = format!("{}-", prefix);
                    results.push(hit);
                }
            }
        }
    };
    results
}

pub fn find_sub_words(raw_words: &BTreeSet<String>) -> BTreeMap<String, Entry> {
    let mut sub_word_map: BTreeMap<String, Entry> = BTreeMap::new();
    for sub_word in raw_words {
        let big_words = find_big_words(raw_words, sub_word);
        if big_words.len() >= FEWEST_BIG_WORDS && big_words.len() <= MOST_BIG_WORDS {
            let key = big_words.join(", ");
            let full_results = big_words.iter().map(|w| {
                w.replace("-", sub_word)
            }).collect();
            let sub_word = SubWord {word: sub_word.to_string(), words: full_results};
            sub_word_map.entry(key)
                .and_modify(|e|e.sub_words.push(sub_word.clone()))
                .or_insert(Entry{sub_words: vec![sub_word.clone()]});
        }
    }
    sub_word_map
}
fn load_raw_words() -> BTreeSet<String> {
    let mut word_count = 0;
    let mut raw_words: BTreeSet<String> = BTreeSet::new();
    println!("Reading file {}", RAW_WORD_FILE_NAME);
    let regular_words = fs::read_to_string(RAW_WORD_FILE_NAME).expect("File not found");
    for regular_word in regular_words.lines() {
        raw_words.insert(regular_word.to_string());
        word_count += 1;
    }
    println!("{} words loaded", word_count);
    raw_words

}

fn summarize_little_words(big_words: BTreeMap<String,Entry>) {
    let mut little_words: BTreeSet<String> = BTreeSet::new();
    for entry in big_words.values() {
        for subword in &entry.sub_words {
            little_words.insert(subword.word.clone());
        }
    }
    println!("Total of {} little words", little_words.len());
    let file = File::create("../little_words.txt").expect("Unable to open output file");
    let mut writer = BufWriter::new(file);
    for word in little_words {
        writeln!(writer, "{word}").expect("Error writing to file");
    }
    writer.flush().expect("Error flushing output");
}

fn main() -> io::Result<()> {
    let raw_words = load_raw_words();
    let link_map = find_sub_words(&raw_words);
    let serialized = serde_json::to_string_pretty(& link_map).unwrap();
    println!("Writing file {}", BIG_WORD_FILE_NAME);
    fs::write(BIG_WORD_FILE_NAME, serialized).expect("Error writing file");
    println !("{} entries written to {BIG_WORD_FILE_NAME}", link_map.len());
    summarize_little_words(link_map);
    Ok(())
}
