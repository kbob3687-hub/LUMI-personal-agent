//! Embed the generated icon and version resource on 64-bit Windows without
//! requiring a second compiler (rc.exe or windres) in the Rust GNU kit.
//! Layout follows Microsoft's PE/COFF resource directory specification.
use std::{env, fs, path::PathBuf};
type Bytes = Vec<u8>;
fn u16le(v: &mut Bytes, n: u16) {
    v.extend(n.to_le_bytes());
}
fn u32le(v: &mut Bytes, n: u32) {
    v.extend(n.to_le_bytes());
}
fn align(v: &mut Bytes) {
    while v.len() % 4 != 0 {
        v.push(0);
    }
}
fn utf16(s: &str) -> Bytes {
    s.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}
fn block(key: &str, value: &[u8], string: bool, children: &[Bytes]) -> Bytes {
    let mut out = vec![0, 0];
    u16le(
        &mut out,
        (value.len() / (if string { 2 } else { 1 })) as u16,
    );
    u16le(&mut out, string as u16);
    out.extend(utf16(key));
    align(&mut out);
    out.extend(value);
    for child in children {
        align(&mut out);
        out.extend(child);
    }
    let n = out.len() as u16;
    out[0..2].copy_from_slice(&n.to_le_bytes());
    out
}
fn version() -> Bytes {
    let version = env!("CARGO_PKG_VERSION");
    let mut nums = version.split('.').map(|n| n.parse::<u32>().unwrap_or(0));
    let ms = nums.next().unwrap_or(1) << 16 | nums.next().unwrap_or(0);
    let ls = nums.next().unwrap_or(0) << 16;
    let fixed = [
        0xfeef04bd, 0x00010000, ms, ls, ms, ls, 0x3f, 0, 0x00040004, 1, 0, 0, 0,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect::<Bytes>();
    let info = [
        ("ProductName", "LUMI"),
        ("FileDescription", "LUMI · 星光小屋"),
        ("FileVersion", version),
        ("ProductVersion", version),
        ("OriginalFilename", "LUMI.exe"),
        ("InternalName", "lumi"),
        ("LegalCopyright", "LUMI contributors · MIT"),
    ];
    let items = info.map(|(k, v)| block(k, &utf16(v), true, &[]));
    let table = block("080404B0", &[], true, &items);
    let strings = block("StringFileInfo", &[], true, &[table]);
    let translation = block("Translation", &[4, 8, 0xb0, 4], false, &[]);
    let var = block("VarFileInfo", &[], true, &[translation]);
    block("VS_VERSION_INFO", &fixed, false, &[strings, var])
}

fn directory(v: &mut Bytes, count: usize) -> usize {
    let offset = v.len();
    v.extend([0; 14]);
    u16le(v, count as u16);
    v.resize(v.len() + count * 8, 0);
    offset
}
fn entry(v: &mut [u8], offset: usize, index: usize, id: usize, target: usize, is_table: bool) {
    let at = offset + 16 + index * 8;
    let tag = if is_table { 0x8000_0000 } else { 0 };
    v[at..at + 4].copy_from_slice(&(id as u32).to_le_bytes());
    v[at + 4..at + 8].copy_from_slice(&(target as u32 | tag).to_le_bytes());
}
fn object(ico: &[u8]) -> Bytes {
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut group = ico[..6].to_vec();
    let mut icons = Vec::with_capacity(n);
    for index in 0..n {
        let pos = 6 + index * 16;
        let word = |k| u32::from_le_bytes(ico[k..k + 4].try_into().unwrap()) as usize;
        let (size, offset) = (word(pos + 8), word(pos + 12));
        icons.push(ico[offset..offset + size].to_vec());
        group.extend(&ico[pos..pos + 12]);
        u16le(&mut group, (index + 1) as u16);
    }
    // RT_ICON, RT_GROUP_ICON, RT_VERSION, RT_MANIFEST. Common Controls v6
    // is required by the native Edit fields to show their hint text.
    let manifest = include_bytes!("assets/lumi.manifest").to_vec();
    let types = [
        (3, icons),
        (14, vec![group]),
        (16, vec![version()]),
        (24, vec![manifest]),
    ];
    let mut data = vec![];
    let root = directory(&mut data, types.len());
    let mut leaves = Vec::new();
    for (t, (kind, values)) in types.iter().enumerate() {
        let names = directory(&mut data, values.len());
        entry(&mut data, root, t, *kind, names, true);
        for (i, value) in values.iter().enumerate() {
            let langs = directory(&mut data, 1);
            entry(&mut data, names, i, i + 1, langs, true);
            leaves.push((langs, value));
        }
    }
    let mut offsets = vec![];
    let mut payload_start = data.len() + 16 * leaves.len();
    for (langs, bytes) in &leaves {
        let at = data.len();
        entry(&mut data, *langs, 0, 0, at, false);
        offsets.push(at as u32);
        u32le(&mut data, payload_start as u32);
        u32le(&mut data, bytes.len() as u32);
        data.extend([0; 8]);
        payload_start += (bytes.len() + 3) & !3;
    }
    for (_, bytes) in leaves {
        data.extend(bytes);
        align(&mut data);
    }
    let mut obj = vec![];
    let reloc_at = 60 + data.len() as u32;
    u16le(&mut obj, 0x8664);
    u16le(&mut obj, 1);
    u32le(&mut obj, 0);
    u32le(&mut obj, reloc_at + offsets.len() as u32 * 10);
    u32le(&mut obj, 1);
    u32le(&mut obj, 0);
    obj.extend(b".rsrc\0\0\0");
    obj.extend([0; 8]);
    u32le(&mut obj, data.len() as u32);
    u32le(&mut obj, 60);
    u32le(&mut obj, reloc_at);
    u32le(&mut obj, 0);
    u16le(&mut obj, offsets.len() as u16);
    u16le(&mut obj, 0);
    u32le(&mut obj, 0x40300040);
    obj.extend(data);
    for off in offsets {
        u32le(&mut obj, off);
        u32le(&mut obj, 0);
        u16le(&mut obj, 3); // ADDR32NB
    }
    obj.extend(b".rsrc\0\0\0");
    u32le(&mut obj, 0);
    u16le(&mut obj, 1);
    u16le(&mut obj, 0);
    obj.extend([3, 0]);
    u32le(&mut obj, 4);
    obj
}
fn main() {
    println!("cargo:rerun-if-changed=assets/lumi.ico");
    println!("cargo:rerun-if-changed=assets/lumi.manifest");
    if !env::var("TARGET").unwrap().starts_with("x86_64-pc-windows") {
        return;
    }
    let Ok(icon) = fs::read("assets/lumi.ico") else {
        println!("cargo:warning=Use cargo run --example icon to generate the app icon");
        return;
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("lumi-resource.obj");
    fs::write(&out, object(&icon)).unwrap();
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bin=lumi=/MANIFEST:NO");
    }
    println!("cargo:rustc-link-arg-bin=lumi={}", out.display());
}
