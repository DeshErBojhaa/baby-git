use anyhow::Result;
use flate2::Compression;
use std::env;
use std::fs::DirEntry;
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
            let hash  = write_tree(".");
            let hash = hex::encode(hash);
            print!("{hash}");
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

fn hash_obj(path: &str) -> String {
    let data = fs::read(path).unwrap();
    let header = format!("blob {}\0", data.len());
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

fn write_tree(path: &str) -> [u8; 20] {
    let mut entries: Vec<DirEntry> = fs::read_dir(path).unwrap().filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    let mut contents = Vec::new();
    for e in entries {
        let name = e.file_name().to_str().unwrap().to_string();
        if name.contains("git") {
            continue;
        }

        let meta = e.metadata().unwrap();
        let (mode, hash) = if meta.is_dir() {
            (0o40000, write_tree(e.path().to_str().unwrap()))
        } else {
            let mode = match meta.is_file() {
                true => meta.mode(),
                false => 0o120_000,
            };
            (mode, hash_blob_from_path(e.path().to_str().unwrap()))
        };
        contents.extend(format!("{mode:o} {name}\0").as_bytes());
        contents.extend(hash);
    }

    let header = format!("tree {}\0", contents.len());
    let sha = sha_bytes(&[header.as_bytes(), &contents].concat());
    let hex_string: String = hex::encode(sha);
    let mut blob = header.as_bytes().to_vec();
    blob.extend(contents);
    let mut zlib_encoder = flate2::read::ZlibEncoder::new(&blob[..], flate2::Compression::none());
    let mut compressed_buf = Vec::new();
    zlib_encoder.read_to_end(&mut compressed_buf).unwrap();
    let dir = format!(".git/objects/{}", &hex_string[..2]);
    fs::create_dir_all(&dir).unwrap();

    let file = format!("{}/{}", dir, &hex_string[2..]);
    fs::write(file, compressed_buf).unwrap();

    sha
}

fn hash_blob_from_path(path: &str) -> [u8; 20] {
    let mut object = std::fs::File::open(path).unwrap();
    let mut buf = Vec::new();
    let size = object.read_to_end(&mut buf).unwrap();
    let header = format!("blob {size}\0");

    sha_bytes(&[header.as_bytes(), &buf].concat())
}

fn sha_bytes(data: &[u8]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    hasher.update(data);
    hasher.finalize().as_slice().try_into().unwrap()
}