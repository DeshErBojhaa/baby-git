#[allow(unused_imports)]
use std::env;
use std::{fs, io::Read};
use flate2::bufread::ZlibDecoder;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    let args: Vec<String> = env::args().collect();
    match args[1].as_str() {
        "init" => {
            fs::create_dir(".git").unwrap();
            fs::create_dir(".git/objects").unwrap();
            fs::create_dir(".git/refs").unwrap();
            fs::write(".git/HEAD", "ref: refs/heads/main\n").unwrap();
            println!("Initialized git directory")
        }
        "cat-file" => {
            let hash = &args[3];
            let path = format!(".git/objects/{}/{}", &hash[..2], &hash[2..]);
            eprintln!("Path: {}", path);
            let content = fs::read(path).unwrap();
            let mut decoder = ZlibDecoder::new(&content[..]);
            let mut decompressed = Vec::new();
            decoder.read_to_end(&mut decompressed).unwrap();
            let null_pos = decompressed.iter().position(|&x| x == 0).unwrap();
            let content = decompressed.split_off(null_pos + 1);
            print!("{}", String::from_utf8_lossy(content.as_slice()));
        }
        _ => {
            println!("unknown command: {}", args[1]);
        }
    }
}
