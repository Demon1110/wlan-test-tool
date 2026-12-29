//! 发布打包：把 release 二进制、README、LICENSE 与 docs/ 打成 `dist/wstt-<version>.zip`。
//!
//! 由 mise `package` 任务在 release 构建后调用，不参与常规 release 产物。

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let version = env!("CARGO_PKG_VERSION");
    let root = PathBuf::from(".");

    let bin_name = if cfg!(windows) { "wstt.exe" } else { "wstt" };
    let bin_path = root.join("target").join("release").join(bin_name);
    if !bin_path.exists() {
        return Err(format!(
            "未找到 release 二进制 {}，请先执行 cargo build --release",
            bin_path.display()
        )
        .into());
    }

    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    let zip_path = dist.join(format!("wstt-{version}.zip"));
    let zip_file = fs::File::create(&zip_path)?;
    let mut writer = ZipWriter::new(zip_file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let top = format!("wstt-{version}");

    // release 二进制。
    writer.start_file(format!("{top}/{bin_name}"), options)?;
    writer.write_all(&fs::read(&bin_path)?)?;

    // 根级许可证与说明文档。
    for name in ["README.md", "LICENSE"] {
        let src = root.join(name);
        if src.exists() {
            writer.start_file(format!("{top}/{name}"), options)?;
            writer.write_all(&fs::read(&src)?)?;
        }
    }

    // docs 目录递归保留原结构。
    let docs = root.join("docs");
    if docs.exists() {
        add_dir(&mut writer, &docs, &format!("{top}/docs"), options)?;
    }

    writer.finish()?;
    println!("已生成 {}", zip_path.display());
    Ok(())
}

/// 递归写入目录及其文件，zip 内路径统一使用 `/` 分隔。
fn add_dir(
    writer: &mut ZipWriter<fs::File>,
    dir: &Path,
    zip_dir: &str,
    options: SimpleFileOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    writer.add_directory(format!("{zip_dir}/"), options)?;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let rel = path.strip_prefix(dir)?;
        let zip_rel = rel.to_string_lossy().replace('\\', "/");
        if path.is_dir() {
            add_dir(writer, &path, &format!("{zip_dir}/{zip_rel}"), options)?;
        } else {
            writer.start_file(format!("{zip_dir}/{zip_rel}"), options)?;
            writer.write_all(&fs::read(&path)?)?;
        }
    }
    Ok(())
}
