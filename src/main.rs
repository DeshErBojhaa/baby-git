use anyhow::Result;
use flate2::Compression;
use std::env;
use std::os::unix::fs::MetadataExt;
use std::{fs, io::Read, io::Cursor};
use flate2::bufread::{ZlibEncoder, ZlibDecoder};
use sha1::{Sha1, Digest};

fn main() -> Result<()> {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();

    match args[1].as_str() {
        "init" => {
            fs::create_dir(".git")?;
            fs::create_dir(".git/objects")?;
            fs::create_dir(".git/refs")?;
            fs::write(".git/HEAD", "ref: refs/heads/main\n")?;
            println!("Initialized git directory")
        }
        "cat-file" => {
            let hash = &args[3];
            let path = format!(".git/objects/{}/{}", &hash[..2], &hash[2..]);
            let content = fs::read(path)?;
            let mut decoder = ZlibDecoder::new(&content[..]);
            let mut decompressed = Vec::new();
            decoder.read_to_end(&mut decompressed)?;
            let null_pos = decompressed.iter().position(|&x| x == 0).unwrap();
            let content = decompressed.split_off(null_pos + 1);
            print!("{}", String::from_utf8_lossy(content.as_slice()));
        }
        "hash-object" => {
            let sha_hash = hash_obj(&args[3]);
            println!("{sha_hash}");
            
        }
        "ls-tree" => {
            let hash = args[3].to_owned();
            let st = ls_tree(hash);
            println!("{}", st);
        }
        "write-tree" => {
            let entires  = hash_dir_collect(".");
            let hash = hash_dir_write(entires);
            print!("{:?}", hash)
        }
        _ => {
            println!("unknown command: {}", args[1]);
        }
    }
    Ok(())
}

fn ls_tree(sha_hash: String) -> String {
    let path = format!(".git/objects/{}/{}", &sha_hash[..2], &sha_hash[2..]);
    let content = fs::read(path).unwrap();
    let mut decoder = ZlibDecoder::new(&content[..]);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).unwrap();
    let mut buf = Vec::new();
    let mut ret = Vec::new();
    let mut null = false;
    let mut space = false;

    for b in decompressed {
        if b == 0 {
            if null && space {
                buf.push(b'\n');
                ret.append(&mut buf);
                buf.clear();
                space = false;
            } else {
                null = true;
            }
        } else if b == b' ' {
            space = true;
            buf.clear();
        } else {
            buf.push(b);
        }
    }
    String::from_utf8(ret).unwrap().trim().to_string()
}

#[derive(Debug)]
struct FileEntry { name: String, mode: u32, hash: String }

fn hash_obj(path: &str) -> String {
    let data = fs::read(path).unwrap();
    let header = format!("blob {}\0", data.len());
    write_hash(data, header)
}

fn hash_dir_write(entry: Vec<FileEntry>) -> String {
    let mut data: Vec<u8> = Vec::new();
    for e in entry {
        let mode = e.mode.to_le_bytes();
        let mode = mode.as_slice();
        let name = e.name.as_bytes();
        let hash = e.hash.as_bytes();
        let concat = [mode, name, hash].concat();
        data.extend_from_slice(&concat);
    }

    let header = format!("tree {}\0", data.len());
    write_hash(data, header)
}

fn write_hash(data: Vec<u8>, header: String) -> String {
    let content = [header.as_bytes(), &data].concat();

    let mut encoder = ZlibEncoder::new(Cursor::new(content.clone()), Compression::default());
    let mut hash = Vec::new();
    encoder.read_to_end(&mut hash).unwrap();
    
    let mut hasher = Sha1::new();
    hasher.update(&content);
    let result = hasher.finalize();
    let sha_hash = format!("{:02x}", result);

    let dir = format!(".git/objects/{}", &sha_hash[..2]);
    fs::create_dir_all(&dir).unwrap();
    let file = format!("{}/{}", dir, &sha_hash[2..]);
    fs::write(file, hash).unwrap();
    sha_hash
}

fn hash_dir_collect(path: &str) -> Vec<FileEntry> {
    let mut tmp: Vec<FileEntry> = Vec::new();
    let paths = fs::read_dir(path).unwrap();
    for p in paths {
        let e = p.unwrap();
        let meta = e.metadata().unwrap();
        let name = e.file_name().into_string().unwrap();
        if name.contains("git") {
            continue;
        }
        let mode = e.metadata().unwrap().mode();
        if meta.is_file() {
            let hash = hash_obj(e.path().to_str().unwrap());
            let entry = FileEntry{name, mode, hash};
            tmp.push(entry);
        } else if meta.is_dir() {
            let entries = hash_dir_collect(e.path().to_str().unwrap());
            let hash = hash_dir_write(entries);
            let entry = FileEntry{name, mode, hash};
            tmp.push(entry);
        }
    }
    tmp.sort_by(|x, y| x.name.cmp(&y.name));
    tmp
}
