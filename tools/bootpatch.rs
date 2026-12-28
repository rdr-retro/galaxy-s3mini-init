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

struct Boot { page: usize, ksize: usize, rsize: usize, ssize: usize,
    kaddr: u32, raddr: u32, saddr: u32, tags: u32 }
// BoardConfig golden (GT-I8190): base 0x00000000, pagesize 2048,
// kernel_offset 0x00008000, ramdisk_offset 0x02000000,
// tags_offset 0x00000100, second_offset 0x00f00000.
// v0.8 heredaba la cabecera original sin fijar ni registrar estas
// direcciones: variable no medida en el bootloop.
const GOLDEN_PAGE: usize = 2048;
const GOLDEN_KADDR: u32 = 0x0000_8000;
const GOLDEN_RADDR: u32 = 0x0200_0000;
const GOLDEN_SADDR: u32 = 0x00f0_0000;
const GOLDEN_TAGS: u32 = 0x0000_0100;
fn parse(b: &[u8]) -> Boot {
    if b.len() < 2048 || &b[0..8] != b"ANDROID!" {
        eprintln!("ERROR: no es boot.img ANDROID!"); exit(2);
    }
    let page = u32le(b, 36) as usize;
    if page < 512 || page > 65536 || !page.is_power_of_two() {
        eprintln!("ERROR: page_size raro {page}"); exit(2);
    }
    Boot { page, ksize: u32le(b,8) as usize, rsize: u32le(b,16) as usize, ssize: u32le(b,24) as usize,
        kaddr: u32le(b,12), raddr: u32le(b,20), saddr: u32le(b,28), tags: u32le(b,32) }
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
        if off + 110 > data.len() || (&data[off..off+6] != b"070701" && &data[off..off+6] != b"070702") { return None; }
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
            // modo regular 0755, uid/gid 0, nlink 1: si el init stock
            // era hardlink (nlink>1), el kernel podria enlazarlo con
            // otra entrada y no ejecutar estos bytes.
            hdr[14..22].copy_from_slice(b"000081ED");
            hdr[22..30].copy_from_slice(b"00000000");
            hdr[30..38].copy_from_slice(b"00000000");
            hdr[38..46].copy_from_slice(b"00000001");
            // 070702 (crc): checksum = suma simple de bytes de datos.
            // v0.8 dejaba el checksum del init stock.
            if &hdr[0..6] == b"070702" {
                let sum: u32 = new_init.iter().map(|&x| x as u32).sum();
                hdr[102..110].copy_from_slice(format!("{sum:08X}").as_bytes());
            } else {
                hdr[102..110].copy_from_slice(b"00000000");
            }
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


// v1.0 discriminante: renombra el init original a init.orig intacto
// (mismo ino/nlink/datos: los hardlinks siguen apuntando a el) e
// inserta nuestro wrapper como init con ino unico. Resto byte a byte.
fn cpio_wrap(data: &[u8], wrapper: &[u8]) -> Option<Vec<u8>> {
    // Primera pasada: ino maximo y validar estructura.
    let mut off = 0usize; let mut max_ino = 0usize; let mut found = false;
    loop {
        if off + 110 > data.len() || (&data[off..off+6] != b"070701" && &data[off..off+6] != b"070702") { return None; }
        let ino = hex8(&data[off+6..off+14])?;
        let namesize = hex8(&data[off+94..off+102])?;
        let filesize = hex8(&data[off+54..off+62])?;
        let name_start = off + 110;
        let name_end = name_start.checked_add(namesize)?;
        if name_end > data.len() { return None; }
        let name = &data[name_start..name_end.saturating_sub(1)];
        let data_start = (name_end + 3) & !3;
        let data_end = data_start.checked_add(filesize)?;
        if data_end > data.len() { return None; }
        max_ino = max_ino.max(ino);
        if name == b"TRAILER!!!" { break; }
        if name == b"init" || name == b"./init" { found = true; }
        off = (data_end + 3) & !3;
    }
    if !found { return None; }
    let mut out = Vec::with_capacity(data.len() + wrapper.len() + 512);
    let mut off = 0usize; let mut inserted = false;
    loop {
        let namesize = hex8(&data[off+94..off+102])?;
        let filesize = hex8(&data[off+54..off+62])?;
        let name_start = off + 110;
        let name_end = name_start + namesize;
        let name = &data[name_start..name_end.saturating_sub(1)];
        let data_start = (name_end + 3) & !3;
        let data_end = data_start + filesize;
        let next = (data_end + 3) & !3;
        if name == b"TRAILER!!!" {
            if !inserted { return None; }
            out.extend_from_slice(&data[off..next.min(data.len())]);
            while out.len() % 512 != 0 { out.push(0); }
            if out.len() < data.len() { out.resize(data.len(), 0); }
            return Some(out);
        }
        if (name == b"init" || name == b"./init") && !inserted {
            // Wrapper como init, ino unico, 0755 uid/gid 0 nlink 1.
            let mut hdr = data[off..off+110].to_vec();
            hdr[6..14].copy_from_slice(format!("{:08X}", max_ino + 1).as_bytes());
            hdr[14..22].copy_from_slice(b"000081ED");
            hdr[22..30].copy_from_slice(b"00000000");
            hdr[30..38].copy_from_slice(b"00000000");
            hdr[38..46].copy_from_slice(b"00000001");
            hdr[54..62].copy_from_slice(format!("{:08X}", wrapper.len()).as_bytes());
            hdr[94..102].copy_from_slice(b"00000005"); // "init\0"
            if &hdr[0..6] == b"070702" {
                let sum: u32 = wrapper.iter().map(|&x| x as u32).sum();
                hdr[102..110].copy_from_slice(format!("{sum:08X}").as_bytes());
            } else { hdr[102..110].copy_from_slice(b"00000000"); }
            out.extend_from_slice(&hdr);
            out.extend_from_slice(b"init\0");
            while out.len() % 4 != 0 { out.push(0); }
            out.extend_from_slice(wrapper);
            while out.len() % 4 != 0 { out.push(0); }
            // Init original renombrado a init.orig, todo lo demas igual.
            let mut hdr2 = data[off..off+110].to_vec();
            hdr2[94..102].copy_from_slice(b"0000000A"); // "init.orig\0"
            out.extend_from_slice(&hdr2);
            out.extend_from_slice(b"init.orig\0");
            while out.len() % 4 != 0 { out.push(0); }
            out.extend_from_slice(&data[data_start..data_end]);
            while out.len() % 4 != 0 { out.push(0); }
            inserted = true;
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
    if a[1] == "cpio-wrap" {
        if a.len() < 5 { exit(2); }
        let rd = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR ramdisk: {e}"); exit(2); });
        let init = fs::read(&a[3]).unwrap_or_else(|e| { eprintln!("ERROR init: {e}"); exit(2); });
        match cpio_wrap(&rd, &init) {
            Some(out) => { fs::write(&a[4], &out).unwrap();
                println!("cpio: wrapper como init, original como init.orig, {} -> {} bytes", rd.len(), out.len()); }
            None => { eprintln!("ERROR: cpio newc no reconocido o sin /init"); exit(2); }
        }
        return;
    }
    let boot = fs::read(&a[2]).unwrap_or_else(|e| { eprintln!("ERROR leyendo boot: {e}"); exit(2); });
    let hd = parse(&boot);
    let (koff, roff, soff, end) = offsets(&hd);
    if end > boot.len() { eprintln!("ERROR: boot truncado end={end} len={}", boot.len()); exit(2); }
    match a[1].as_str() {
        "info" => {
            let cmdline = String::from_utf8_lossy(&boot[64..576]).trim_end_matches('\0').to_string();
            let trailer = &boot[end..];
            let tprint: String = trailer.iter().take(32)
                .map(|&x| if (32..127).contains(&x) { x as char } else { '.' }).collect();
            println!("page={} kernel={}@{:#010x} ramdisk={}@{:#010x} second={}@{:#010x} tags={:#010x} total={} trailer={} trailer_ascii={:?} cmdline={:?}",
                hd.page, hd.ksize, hd.kaddr, hd.rsize, hd.raddr, hd.ssize, hd.saddr, hd.tags,
                boot.len(), boot.len() - end, tprint, cmdline);
        }
        "extract" => {
            if a.len() < 4 { exit(2); }
            fs::write(&a[3], &boot[roff..roff + hd.rsize]).unwrap();
            println!("ramdisk {} bytes", hd.rsize);
        }
        "pack" => {
            if a.len() < 5 { exit(2); }
            let ram = fs::read(&a[3]).unwrap();
            // v1.0: cabecera original EXACTA salvo ramdisk_size e id.
            // v0.9 cambio cmdline "" -> console=ttyS1 y trunco el
            // trailer: variables nuestras, fuera. La cabecera ya era
            // golden exacta segun el log de v0.9.
            let page = hd.page;
            let mut out = vec![0u8; page];
            out[..page.min(boot.len())].copy_from_slice(&boot[..page.min(boot.len())]);
            put32(&mut out, 16, ram.len() as u32);
            eprintln!("pack preserva cabecera/cmdline originales page={page} kernel@{:#x} ramdisk@{:#x} second@{:#x} tags@{:#x}",
                hd.kaddr, hd.raddr, hd.saddr, hd.tags);
            let kernel = &boot[koff..koff + hd.ksize];
            let second = &boot[soff..soff + hd.ssize];
            let mut iddata = Vec::new();
            iddata.extend_from_slice(kernel); iddata.extend_from_slice(&(hd.ksize as u32).to_le_bytes());
            iddata.extend_from_slice(&ram); iddata.extend_from_slice(&(ram.len() as u32).to_le_bytes());
            iddata.extend_from_slice(second); iddata.extend_from_slice(&(hd.ssize as u32).to_le_bytes());
            let id = sha1(&iddata);
            out[576..596].copy_from_slice(&id);
            out[596..608].copy_from_slice(&[0u8; 12]);
            let mut push = |out: &mut Vec<u8>, data: &[u8]| {
                out.extend_from_slice(data);
                let pad = align(data.len(), page) - data.len();
                out.extend(std::iter::repeat(0u8).take(pad));
            };
            push(&mut out, kernel);
            push(&mut out, &ram);
            push(&mut out, second);
            // Trailer integro: todos sus bytes no nulos tras el nuevo
            // fin, y relleno de ceros hasta el tamano original leido
            // de la particion. Nada se trunca ni se pierde.
            let mut trailer = &boot[end..];
            while trailer.last() == Some(&0) { trailer = &trailer[..trailer.len() - 1]; }
            out.extend_from_slice(trailer);
            if out.len() < boot.len() { out.resize(boot.len(), 0); }
            fs::write(&a[4], &out).unwrap();
            println!("nuevo boot {} bytes (ramdisk {}, trailer no nulo {})", out.len(), ram.len(), trailer.len());
        }
        _ => exit(2),
    }
}
