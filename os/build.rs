use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

const APP_SOURCE_DIR: &str = "../user/src/bin";
const APP_TARGET_DIR: &str = "../user/target/riscv64gc-unknown-none-elf/release";

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed={APP_SOURCE_DIR}");
    let mut apps = Vec::new();
    for entry in fs::read_dir(APP_SOURCE_DIR)? {
        let path = entry?.path();
        if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            let name = path.file_stem().and_then(|stem| stem.to_str()).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "invalid application filename")
            })?;
            apps.push(name.to_owned());
        }
    }
    apps.sort_unstable();
    let last_app = apps.len().checked_sub(1).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "no application source files found")
    })?;

    for app in &apps {
        let bin = format!("{APP_TARGET_DIR}/{app}.bin");
        println!("cargo:rerun-if-changed={bin}");
        if !Path::new(&bin).is_file() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("{bin} is missing. Run make build in the user directory first"),
            ));
        }
    }

    let mut asm = File::create("link_app.S")?;
    writeln!(asm, "    .section .data.apps,\"aw\",@progbits")?;
    writeln!(asm, "    .balign 8\n    .global _num_app\n_num_app:")?;
    writeln!(asm, "    .quad {}", apps.len())?;
    for index in 0..apps.len() {
        writeln!(asm, "    .quad app_{index}_start")?;
    }
    writeln!(asm, "    .quad app_{last_app}_end")?;

    for (index, app) in apps.iter().enumerate() {
        writeln!(asm, "    .global app_{index}_start, app_{index}_end")?;
        writeln!(asm, "app_{index}_start:")?;
        writeln!(asm, "    .incbin \"{APP_TARGET_DIR}/{app}.bin\"")?;
        writeln!(asm, "app_{index}_end:")?;
    }
    Ok(())
}
