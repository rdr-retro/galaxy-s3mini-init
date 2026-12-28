//! bootpatch: extrae/reempaqueta ramdisk de un boot.img clásico v0
//! sin tocar kernel/second/trailer. Uso:
//!   bootpatch extract <boot.img> <ramdisk.gz>
//!   bootpatch pack <boot.img> <ramdisk.gz> <out.img>
//!   bootpatch info <boot.img>
use std::fs;
use std::process::exit;

fn u32le(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o+1], b[o+2], b[o+3]]) }
fn put32(b: &mut [u8], o: usize, v: u32) { b[o..o+4].copy_from_slice(&v.to_le_bytes()); }
fn align(n: usize, page: usize) -> usize { (n + page - 1) / page * page }

struct Boot { page: usize, ksize: usize, rsize: usize, ssize: usize }
fn parse(b: &[u8]) -> Boot {
    if b.len() < 2048 || &b[0..8] != b"ANDROID!" {
        eprintln!("ERROR: no es boot.img ANDROID!"); exit(2);
    }
    let page = u32le(b, 36) as usize;
    if page < 512 || page > 65536 || !page.is_power_of_two() {
        eprintln!("ERROR: page_size raro {page}"); exit(2);
    }
    Boot { page, ksize: u32le(b,8) as usize, rsize: u32le(b,16) as usize, ssize: u32le(b,24) as usize }
}
fn offsets(b: &Boot) -> (usize, usize, usize, usize) {
    let k = b.page;
    let r = k + align(b.ksize, b.page);
    let s = r + align(b.rsize, b.page);
    let end = s + align(b.ssize, b.page);
    (k, r, s, end)
}
// SHA-1 mínimo para el campo id del header
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bitlen = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 { w[i] = u32::from_be_bytes([chunk[i*4],chunk[i*4+1],chunk[i*4+2],chunk[i*4+3]]); }
        for i in 16..80 { w[i] = (w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]).rotate_left(1); }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let tmp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[i]);
            e = d; d = c; c = b.rotate_left(30); b = a; a = tmp;
        }
        h[0]=h[0].wrapping_add(a); h[1]=h[1].wrapping_add(b); h[2]=h[2].wrapping_add(c);
        h[3]=h[3].wrapping_add(d); h[4]=h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for i in 0..5 { out[i*4..i*4+4].copy_from_slice(&h[i].to_be_bytes()); }
    out
}


// Reemplaza SOLO la entrada `init` de un cpio newc en sitio: el resto
// de entradas (nodos /dev, enlaces, permisos) queda byte a byte igual.
// Extraer y reempaquetar con busybox cpio perdia nodos y permisos.
fn hex8(b: &[u8]) -> Option<usize> {
    std::str::from_utf8(b).ok().and_then(|t| usize::from_str_radix(t.trim(), 16).ok())
}
fn cpio_replace(data: &[u8], new_init: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len() + new_init.len());
    let mut off = 0usize;
    let mut replaced = false;
    loop {
        if off + 110 > data.len() || &data[off..off+6] != b"070701" { return None; }
        let namesize = hex8(&data[off+94..off+102])?;
        let filesize = hex8(&data[off+54..off+62])?;
        let name_start = off + 110;
        let name_end = name_start.checked_add(namesize)?;
        if name_end > data.len() { return None; }
        let name = &data[name_start..name_end.saturating_sub(1)];
        let data_start = (name_end + 3) & !3;
        let data_end = data_start.checked_add(filesize)?;
        if data_end > data.len() { return None; }
        let next = (data_end + 3) & !3;
        if name == b"TRAILER!!!" {
            if !replaced { return None; }
            out.extend_from_slice(&data[off..next.min(data.len())]);
            // Relleno final a bloque de 512 como el original si lo habia.
            let total = data.len();
            if out.len() < total { out.resize(total, 0); }
            return Some(out);
        }
        if (name == b"init" || name == b"./init") && !replaced {
            let mut hdr = data[off..off+110].to_vec();
            hdr[54..62].copy_from_slice(format!("{:08X}", new_init.len()).as_bytes());
            // modo regular 0755 conservando el resto de campos
            hdr[14..22].copy_from_slice(b"000081ED");
            out.extend_from_slice(&hdr);
            out.extend_from_slice(&data[name_start..name_end]);
            while out.len() % 4 != 0 { out.push(0); }
            out.extend_from_slice(new_init);
            while out.len() % 4 != 0 { out.push(0); }
            replaced = true;
        } else {
            out.extend_from_slice(&data[off..next.min(data.len())]);
        }
        off = next;
    }
}

// Formato del ramdisk por magic, dentro del binario: en TWRP viejo
// `head -c 2 | od -An -tx1` devolvia vacio y el instalador abortaba
// con "ramdisk no es gzip ()" aunque el ramdisk era gzip valido.
fn ramdisk_format(b: &[u8]) -> String {
    if b.len() >= 2 && b[0] == 0x1f && b[1] == 0x8b { return "gzip".into(); }
    if b.len() >= 6 && &b[0..6] == b"\xfd7zXZ\x00" { return "xz".into(); }
    if b.len() >= 6 && (&b[0..6] == b"070701" || &b[0..6] == b"070702") { return "cpio".into(); }
    if b.len() >= 3 && &b[0..3] == b"BZh" { return "bzip2".into(); }
    if b.len() >= 4 && &b[0..4] == b"\x04\x22\x4d\x18" { return "lz4".into(); }
    // LZMA-alone: props 0x5d + dict_size + tamano (a menudo 0xff..)
    if b.len() >= 13 && b[0] == 0x5d && b[5..13].iter().all(|&x| x == 0xff) {
        return "lzma".into();
    }
    let hex: Vec<String> = b.iter().take(6).map(|x| format!("{x:02x}")).collect();
    format!("desconocido:{}", hex.join(""))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 { eprintln!("uso: bootpatch extract|pack|info|cpio-replace|ramdisk-format ..."); exit(2); }

    if a[1] == "verify-elf-arm" {
        // init/bootpatch deben ser ELF32 ARM estatico: un binario
        // de otra arquitectura en el ramdisk = bootloop sin log.
        let b = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR elf: {e}"); exit(2); });
        let ok = b.len() > 52 && &b[0..4] == b"\x7fELF" && b[4] == 1 && b[5] == 1
            && u16::from_le_bytes([b[18], b[19]]) == 40; // EM_ARM
        if !ok { eprintln!("ERROR: no es ELF32 ARM"); exit(2); }
        println!("elf32-arm ok {} bytes", b.len());
        return;
    }
    if a[1] == "ramdisk-format" {
        if a.len() < 3 { exit(2); }
        let rd = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR ramdisk: {e}"); exit(2); });
        println!("{}", ramdisk_format(&rd));
        return;
    }
    if a[1] == "cpio-replace" {
        // bootpatch cpio-replace <ramdisk.cpio> <init> <salida.cpio>
        if a.len() < 5 { exit(2); }
        let rd = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR ramdisk: {e}"); exit(2); });
        let init = fs::read(&a[3]).unwrap_or_else(|e| { eprintln!("ERROR init: {e}"); exit(2); });
        match cpio_replace(&rd, &init) {
            Some(out) => { fs::write(&a[4], &out).unwrap();
                println!("cpio: init reemplazado en sitio, {} -> {} bytes", rd.len(), out.len()); }
            None => { eprintln!("ERROR: cpio newc no reconocido o sin /init"); exit(2); }
        }
        return;
    }
    let boot = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR leyendo boot: {e}"); exit(2); });
    let hd = parse(&boot);
    let (koff, roff, soff, end) = offsets(&hd);
    if end > boot.len() { eprintln!("ERROR: boot truncado end={end} len={}", boot.len()); exit(2); }
    match a[1].as_str() {
        "info" => println!("page={} kernel={} ramdisk={} second={} total={} trailer={}",
            hd.page, hd.ksize, hd.rsize, hd.ssize, boot.len(), boot.len() - end),
        "extract" => {
            if a.len() < 4 { exit(2); }
            fs::write(&a[3], &boot[roff..roff + hd.rsize]).unwrap();
            println!("ramdisk {} bytes", hd.rsize);
        }
        "pack" => {
            if a.len() < 5 { exit(2); }
            let ram = fs::read(&a[3]).unwrap();
            let mut out = vec![0u8; hd.page];
            out[..hd.page.min(boot.len())].copy_from_slice(&boot[..hd.page.min(boot.len())]);
            put32(&mut out, 16, ram.len() as u32);
            let kernel = &boot[koff..koff + hd.ksize];
            let second = &boot[soff..soff + hd.ssize];
            // id = sha1(kernel||ksize||ramdisk||rsize||second||ssize)
            let mut iddata = Vec::new();
            iddata.extend_from_slice(kernel); iddata.extend_from_slice(&(hd.ksize as u32).to_le_bytes());
            iddata.extend_from_slice(&ram); iddata.extend_from_slice(&(ram.len() as u32).to_le_bytes());
            iddata.extend_from_slice(second); iddata.extend_from_slice(&(hd.ssize as u32).to_le_bytes());
            let id = sha1(&iddata);
            out[576..596].copy_from_slice(&id);
            out[596..608].copy_from_slice(&[0u8; 12]);
            let mut push = |out: &mut Vec<u8>, data: &[u8]| {
                out.extend_from_slice(data);
                let pad = align(data.len(), hd.page) - data.len();
                out.extend(std::iter::repeat(0u8).take(pad));
            };
            push(&mut out, kernel);
            push(&mut out, &ram);
            push(&mut out, second);
            // Trailer Samsung/dt intacto, pero sin el relleno de ceros
            // de la particion: el instalador lee la particion entera y
            // ese relleno haria el boot nuevo mayor que la particion.
            let mut trailer = &boot[end..];
            while trailer.last() == Some(&0) { trailer = &trailer[..trailer.len() - 1]; }
            out.extend_from_slice(trailer);
            fs::write(&a[4], &out).unwrap();
            println!("nuevo boot {} bytes (ramdisk {})", out.len(), ram.len());
        }
        _ => exit(2),
    }
}
