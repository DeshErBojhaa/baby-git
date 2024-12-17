use anyhow::Result;
use flate2::Compression;
use std::env;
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
            let data = fs::read(&args[3])?;
            let header = format!("blob {}\0", data.len());
            let content = [header.as_bytes(), &data].concat();

            let mut encoder = ZlibEncoder::new(Cursor::new(content.clone()), Compression::default());
            let mut hash = Vec::new();
            encoder.read_to_end(&mut hash)?;
            
            let mut hasher = Sha1::new();
            hasher.update(&content);
            let result = hasher.finalize();
            let hash2 = format!("{:02x}", result);
            print!("{}", hash2);

            let dir = format!(".git/objects/{}", &hash2[..2]);
            fs::create_dir_all(&dir)?;
            let file = format!("{}/{}", dir, &hash2[2..]);
            fs::write(file, hash)?;
        }
        _ => {
            println!("unknown command: {}", args[1]);
        }
    }
    Ok(())
}
