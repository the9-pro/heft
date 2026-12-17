//! File categories by extension: what the treemap colours mean.

use crate::i18n::t;
use gpui_kit::{Hsla, rgb};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)]
pub enum Cat {
    Video,
    Audio,
    Image,
    Archive,
    Doc,
    Code,
    Exec,
    Data,
    Model,
    System,
    Other,
}

pub const CATS: [Cat; 11] = [
    Cat::Video,
    Cat::Audio,
    Cat::Image,
    Cat::Archive,
    Cat::Doc,
    Cat::Code,
    Cat::Exec,
    Cat::Data,
    Cat::Model,
    Cat::System,
    Cat::Other,
];

impl Cat {
    pub fn from_u8(v: u8) -> Cat {
        CATS[(v as usize).min(CATS.len() - 1)]
    }

    pub fn label(self) -> &'static str {
        t(match self {
            Cat::Video => "type-video",
            Cat::Audio => "type-audio",
            Cat::Image => "type-images",
            Cat::Archive => "type-archives",
            Cat::Doc => "type-documents",
            Cat::Code => "type-code",
            Cat::Exec => "type-programs",
            Cat::Data => "type-data",
            Cat::Model => "type-models",
            Cat::System => "type-system",
            Cat::Other => "type-other",
        })
    }

    /// Calm mid-tone colours that read on both the dark and the light card.
    pub fn color(self) -> Hsla {
        rgb(match self {
            Cat::Video => 0x6f8ad0,
            Cat::Audio => 0xa57fd0,
            Cat::Image => 0x56b095,
            Cat::Archive => 0xc79a55,
            Cat::Doc => 0xcf7d62,
            Cat::Code => 0x5aa8c4,
            Cat::Exec => 0xc9708d,
            Cat::Data => 0x8fae5e,
            Cat::Model => 0xd9c05a,
            Cat::System => 0x7d8794,
            Cat::Other => 0x6b7078,
        })
        .into()
    }
}

/// Category of a file name. No allocation: the extension is lowercased on the stack.
pub fn of(name: &str) -> Cat {
    let bytes = name.as_bytes();
    let Some(dot) = bytes.iter().rposition(|b| *b == b'.') else { return Cat::Other };
    let ext = &bytes[dot + 1..];
    if dot == 0 || ext.is_empty() || ext.len() > 12 {
        return Cat::Other;
    }
    let mut buf = [0u8; 12];
    for (o, b) in buf.iter_mut().zip(ext) {
        *o = b.to_ascii_lowercase();
    }
    let ext = std::str::from_utf8(&buf[..ext.len()]).unwrap_or("");
    match ext {
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "m4v" | "flv" | "mpg" | "mpeg" | "m2ts" | "vob" | "3gp" => Cat::Video,
        "mp3" | "flac" | "wav" | "ogg" | "m4a" | "aac" | "opus" | "wma" | "aiff" | "mid" | "bnk" | "wem" => Cat::Audio,
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" | "raw" | "cr2" | "nef" | "arw" | "dng"
        | "psd" | "svg" | "ico" | "avif" | "tga" | "dds" | "exr" | "hdr" => Cat::Image,
        "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "zst" | "tgz" | "cab" | "iso" | "img" | "dmg" | "wim" | "esd"
        | "pak" | "msi" | "msix" | "appx" | "deb" | "rpm" | "pkg" | "apk" | "jar" | "whl" | "nupkg" | "crate" => Cat::Archive,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp" | "rtf" | "epub" | "djvu" | "fb2"
        | "mobi" | "pages" | "numbers" | "key" => Cat::Doc,
        "rs" | "c" | "h" | "cpp" | "hpp" | "cc" | "cs" | "java" | "kt" | "go" | "py" | "js" | "mjs" | "ts" | "tsx" | "jsx" | "rb"
        | "php" | "swift" | "lua" | "sh" | "ps1" | "bat" | "cmd" | "sql" | "html" | "htm" | "css" | "scss" | "json" | "xml"
        | "yaml" | "yml" | "toml" | "ini" | "cfg" | "conf" | "md" | "txt" | "log" | "csv" | "tsv" | "map" | "lock" | "vue"
        | "svelte" | "wgsl" | "glsl" | "hlsl" | "proto" | "ipynb" | "tex" | "rst" => Cat::Code,
        "exe" | "dll" | "so" | "dylib" | "lib" | "a" | "o" | "obj" | "pdb" | "rlib" | "rmeta" | "node" | "wasm" | "class"
        | "pyc" | "pyd" | "ocx" | "com" | "scr" | "efi" | "bin" | "app" | "ilk" | "exp" | "d" => Cat::Exec,
        "db" | "sqlite" | "sqlite3" | "mdb" | "accdb" | "mdf" | "ldf" | "ndf" | "dbf" | "vhd" | "vhdx" | "vmdk" | "vdi"
        | "qcow2" | "ost" | "pst" | "edb" | "parquet" | "arrow" | "feather" | "h5" | "hdf5" | "npy" | "npz" | "lmdb"
        | "rdb" | "wal" | "sst" => Cat::Data,
        "safetensors" | "gguf" | "ggml" | "ckpt" | "onnx" | "pt" | "pth" | "tflite" | "pb" | "mlmodel" | "engine" | "trt"
        | "caffemodel" | "weights" | "mar" => Cat::Model,
        "sys" | "mui" | "cat" | "inf" | "msp" | "mum" | "manifest" | "etl" | "dmp" | "hiv" | "regtrans-ms" | "blf" | "tmp"
        | "swp" | "sdi" | "nls" | "fon" | "ttf" | "otf" | "ttc" | "dat" => Cat::System,
        _ => Cat::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories() {
        assert_eq!(of("Movie.MKV"), Cat::Video);
        assert_eq!(of("model.safetensors"), Cat::Model);
        assert_eq!(of("pagefile.sys"), Cat::System);
        assert_eq!(of(".gitignore"), Cat::Other);
        assert_eq!(of("noext"), Cat::Other);
        assert_eq!(of("a.tar.gz"), Cat::Archive);
    }
}
