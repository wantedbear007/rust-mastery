use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::UNIX_EPOCH;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct FileEntry {
    path: String,
    size: u64,
    modified: String,
    hash: String,
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn walk_directory(path: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if path.is_dir() {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    files.extend(walk_directory(&entry_path));
                } else if entry_path.is_file() {
                    files.push(entry_path);
                }
            }
        }
    }
    files
}

fn hash_file(path: &Path) -> Option<FileEntry> {
    let data = fs::read(path).ok()?;
    let hash = hex_encode(&Sha256::digest(&data));
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    Some(FileEntry {
        path: path.to_string_lossy().to_string(),
        size: metadata.len(),
        modified: modified.to_string(),
        hash,
    })
}

fn search_index<'a>(entries: &'a [FileEntry], query: &str) -> Vec<&'a FileEntry> {
    let query_lower = query.to_lowercase();
    entries
        .iter()
        .filter(|e| e.path.to_lowercase().contains(&query_lower))
        .collect()
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let dir = args.get(1).map(|s| s.as_str()).unwrap_or(".");
    let search_term = args.get(2);

    println!("Indexing directory: {}", dir);
    let files = walk_directory(Path::new(dir));
    println!("Found {} files", files.len());

    let (tx, rx) = mpsc::channel();
    let num_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let chunk_size = (files.len() + num_threads - 1) / num_threads;
    let mut handles = Vec::new();

    for chunk in files.chunks(chunk_size) {
        let tx = tx.clone();
        let chunk: Vec<PathBuf> = chunk.to_vec();
        handles.push(std::thread::spawn(move || {
            for file in chunk {
                if let Some(entry) = hash_file(&file) {
                    let _ = tx.send(entry);
                }
            }
        }));
    }
    drop(tx);

    let mut entries: Vec<FileEntry> = rx.iter().collect();
    entries.sort_by(|a, b| a.path.cmp(&b.path));

    println!("\nIndexed {} files", entries.len());

    if let Some(query) = search_term {
        println!("\nSearching for: {}", query);
        let results = search_index(&entries, query);
        if results.is_empty() {
            println!("No results found");
        } else {
            for entry in results {
                println!(
                    "  {} ({} bytes, modified: {}, hash: {})",
                    entry.path, entry.size, entry.modified, entry.hash
                );
            }
        }
    }

    let json = serde_json::to_string_pretty(&entries)?;
    fs::write("index.json", &json)?;
    println!("\nIndex exported to index.json");

    Ok(())
}
