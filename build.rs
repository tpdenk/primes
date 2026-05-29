use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let mut size = 32_768; // 32KB fallback

    // Try POSIX 'getconf' (Works on Linux/macOS)
    match Command::new("getconf").arg("LEVEL1_DCACHE_SIZE").output() {
        Ok(output)
            if let Ok(s) = String::from_utf8(output.stdout.clone())
                && let Ok(n) = s.trim().parse::<usize>()
                && n > 0 =>
        {
            size = n;
        }
        _ => (),
    }

    // Generate the constant in the output directory
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("l1_cache.rs");
    fs::write(
        &dest_path,
        format!("const L1_CACHE_BYTES: usize = {};\n", size),
    )
    .unwrap();

    println!("cargo:rerun-if-changed=build.rs");
}
