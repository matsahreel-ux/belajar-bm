#![cfg_attr(windows, windows_subsystem = "windows")]
//! BELAJAR BAHASA MELAYU - versi grafik berwarna-warni untuk murid pemulihan.
//! 32 kemahiran, gambar lukisan terbina dalam, maskot, bintang dan konfeti.
//! Gambar tambahan: letak fail  gambar/<perkataan>.png  (contoh: gambar/kucing.png).
//! Fon tambahan: letak  font.ttf  di sebelah program.

mod data;

use data::*;
use macroquad::prelude::*;
use macroquad::rand::ChooseRandom;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::fs;

const W: f32 = 1000.0;
const H: f32 = 680.0;
const FAIL: &str = "kemajuan.txt";

const BUILTIN: &[&str] = &[
    "bola", "bulan", "pisang", "ayam", "kucing", "ikan", "buku", "meja", "kasut", "payung",
    "bunga", "pokok", "rumah", "sekolah", "lembu", "api", "baju", "pensel", "epal", "air",
    "burung", "kereta", "kapal", "anggur", "kerusi", "topi", "nasi", "susu",
];

fn conf() -> Conf {
    Conf {
        window_title: "Belajar Bahasa Melayu".to_string(),
        window_width: W as i32,
        window_height: H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

fn c(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}
fn gelap(col: Color) -> Color {
    Color::new(col.r * 0.65, col.g * 0.65, col.b * 0.65, 1.0)
}
fn rawak(a: f32, b: f32) -> f32 {
    macroquad::rand::gen_range(a, b)
}

// ---------- Aset (fon + gambar luar) ----------
struct Aset {
    font: Option<Font>,
    gambar: HashMap<String, Texture2D>,
}

async fn muat_fon() -> Option<Font> {
    let mut calon: Vec<String> = vec!["font.ttf".to_string()];
    if let Ok(e) = std::env::current_exe() {
        if let Some(p) = e.parent() {
            calon.push(p.join("font.ttf").to_string_lossy().to_string());
        }
    }
    for p in [
        "C:/Windows/Fonts/comicbd.ttf",
        "C:/Windows/Fonts/comic.ttf",
        "C:/Windows/Fonts/segoeui.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    ] {
        calon.push(p.to_string());
    }
    for p in calon {
        if std::path::Path::new(&p).exists() {
            if let Ok(f) = load_ttf_font(&p).await {
                return Some(f);
            }
        }
    }
    None
}

async fn muat_galeri() -> HashMap<String, Texture2D> {
    let mut peta = HashMap::new();
    let mut dirs = vec![std::path::PathBuf::from("gambar")];
    if let Ok(e) = std::env::current_exe() {
        if let Some(p) = e.parent() {
            dirs.push(p.join("gambar"));
        }
    }
    let mut kata: Vec<String> = Vec::new();
    for k in KEMAHIRAN.iter() {
        for (p, o) in k.soalan.iter() {
            for t in std::iter::once(*p).chain(o.iter().copied()) {
                for w in t.split(|ch: char| !ch.is_alphabetic()) {
                    let w = w.to_lowercase();
                    if !w.is_empty() && !kata.contains(&w) {
                        kata.push(w);
                    }
                }
            }
        }
    }
    for w in kata {
        for d in &dirs {
            let f = d.join(format!("{}.png", w));
            if f.exists() {
                if let Ok(t) = load_texture(&f.to_string_lossy()).await {
                    peta.insert(w.clone(), t);
                    break;
                }
            }
        }
    }
    peta
}

// ---------- Teks ----------
fn teks(a: &Aset, s: &str, x: f32, y: f32, size: u16, col: Color) {
    match &a.font {
        Some(f) => {
            draw_text_ex(
                s,
                x,
                y,
                TextParams { font: Some(f), font_size: size, color: col, ..Default::default() },
            );
        }
        None => {
            draw_text(s, x, y, size as f32, col);
        }
    }
}
fn lebar(a: &Aset, s: &str, size: u16) -> f32 {
    measure_text(s, a.font.as_ref(), size, 1.0).width
}
fn teks_tengah(a: &Aset, s: &str, cx: f32, y: f32, size: u16, col: Color) {
    teks(a, s, cx - lebar(a, s, size) / 2.0, y, size, col);
}
fn bungkus(a: &Aset, s: &str, maks: f32, size: u16) -> Vec<String> {
    let mut hasil = Vec::new();
    for baris in s.split('\n') {
        let mut kini = String::new();
        for k in baris.split_whitespace() {
            let cuba = if kini.is_empty() { k.to_string() } else { format!("{} {}", kini, k) };
            if lebar(a, &cuba, size) > maks && !kini.is_empty() {
                hasil.push(kini);
                kini = k.to_string();
            } else {
                kini = cuba;
            }
        }
        hasil.push(kini);
    }
    hasil
}
fn teks_blok(a: &Aset, s: &str, cx: f32, cy: f32, maks: f32, size: u16, col: Color) {
    let baris = bungkus(a, s, maks, size);
    let lh = size as f32 * 1.25;
    let atas = cy - lh * baris.len() as f32 / 2.0;
    for (n, b) in baris.iter().enumerate() {
        teks_tengah(a, b, cx, atas + n as f32 * lh + size as f32 * 0.85, size, col);
    }
}
fn muat_saiz(a: &Aset, s: &str, maks: f32, mula: u16) -> u16 {
    let mut z = mula;
    while z > 24 && lebar(a, s, z) > maks {
        z -= 2;
    }
    z
}

// ---------- Bentuk asas ----------
fn kotak(x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
    let r = r.min(h / 2.0).min(w / 2.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, col);
    draw_rectangle(x, y + r, w, h - 2.0 * r, col);
    draw_circle(x + r, y + r, r, col);
    draw_circle(x + w - r, y + r, r, col);
    draw_circle(x + r, y + h - r, r, col);
    draw_circle(x + w - r, y + h - r, r, col);
}
fn kotak_bayang(x: f32, y: f32, w: f32, h: f32, r: f32, col: Color) {
    kotak(x + 4.0, y + 8.0, w, h, r, c(140, 175, 225));
    kotak(x, y, w, h, r, col);
}
fn lukis_bintang(cx: f32, cy: f32, r: f32, col: Color) {
    let mut p = [vec2(0.0, 0.0); 10];
    for (i, v) in p.iter_mut().enumerate() {
        let a = -PI / 2.0 + i as f32 * PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        *v = vec2(cx + rr * a.cos(), cy + rr * a.sin());
    }
    for i in 0..10 {
        draw_triangle(vec2(cx, cy), p[i], p[(i + 1) % 10], col);
    }
}
fn baris_bintang(cx: f32, cy: f32, r: f32, jarak: f32, n: u8) {
    for k in 0..3 {
        let col = if (k as u8) < n { c(255, 205, 30) } else { Color::new(1.0, 1.0, 1.0, 0.4) };
        lukis_bintang(cx + (k as f32 - 1.0) * jarak, cy, r, col);
    }
}

#[derive(Clone, Copy)]
struct Inp {
    mx: f32,
    my: f32,
    klik: bool,
    t: f32,
    dt: f32,
}
fn dalam(i: Inp, x: f32, y: f32, w: f32, h: f32) -> bool {
    i.mx >= x && i.mx <= x + w && i.my >= y && i.my <= y + h
}
fn butang(a: &Aset, i: Inp, x: f32, y: f32, w: f32, h: f32, label: &str, col: Color, size: u16) -> bool {
    let hov = dalam(i, x, y, w, h);
    let dy = if hov { -3.0 } else { 0.0 };
    kotak(x, y + 5.0 + dy, w, h, h * 0.3, gelap(col));
    kotak(x, y + dy, w, h, h * 0.3, col);
    teks_tengah(a, label, x + w / 2.0, y + dy + h / 2.0 + size as f32 * 0.3, size, WHITE);
    hov && i.klik
}

fn latar(t: f32) {
    let n = 28;
    let nf = n as f32;
    for k in 0..n {
        let f = k as f32 / (nf - 1.0);
        let col = Color::new(0.45 + 0.35 * f, 0.78 + 0.15 * f, 1.0 - 0.05 * f, 1.0);
        draw_rectangle(0.0, H / nf * k as f32, W, H / nf + 1.0, col);
    }
    for k in 0..9 {
        let fk = k as f32;
        let x = ((fk * 173.0 + t * (12.0 + fk * 3.0)) % (W + 200.0)) - 100.0;
        let y = 60.0 + (fk * 79.0) % 520.0 + (t * 0.8 + fk).sin() * 12.0;
        draw_circle(x, y, 28.0 + fk * 3.0, Color::new(1.0, 1.0, 1.0, 0.22));
    }
}

// ---------- Zarah konfeti ----------
struct Zarah {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    col: Color,
    life: f32,
    sz: f32,
}
fn letus(z: &mut Vec<Zarah>, x: f32, y: f32, n: usize) {
    let pal = [c(255, 80, 80), c(255, 200, 40), c(80, 200, 120), c(70, 150, 255), c(190, 110, 240), c(255, 130, 200)];
    for _ in 0..n {
        z.push(Zarah {
            x,
            y,
            vx: rawak(-300.0, 300.0),
            vy: rawak(-560.0, -120.0),
            col: pal[macroquad::rand::gen_range(0usize, 6usize)],
            life: rawak(1.2, 2.4),
            sz: rawak(7.0, 14.0),
        });
    }
}
fn kemas_zarah(z: &mut Vec<Zarah>, dt: f32) {
    for p in z.iter_mut() {
        p.vy += 700.0 * dt;
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.life -= dt;
    }
    z.retain(|p| p.life > 0.0 && p.y < H + 20.0);
    for p in z.iter() {
        draw_rectangle(p.x, p.y, p.sz, p.sz * 0.6, p.col);
    }
}

// ---------- Maskot "Si Pintar" ----------
fn maskot(cx: f32, cy: f32, r: f32, mood: i32, t: f32) {
    let bob = if mood == 1 { -(t * 10.0).sin().abs() * 14.0 } else { (t * 2.0).sin() * 3.0 };
    let cy = cy + bob;
    let kuning = c(255, 196, 56);
    draw_triangle(vec2(cx - 0.85 * r, cy - 0.35 * r), vec2(cx - 0.55 * r, cy - 1.05 * r), vec2(cx - 0.1 * r, cy - 0.75 * r), c(235, 160, 30));
    draw_triangle(vec2(cx + 0.85 * r, cy - 0.35 * r), vec2(cx + 0.55 * r, cy - 1.05 * r), vec2(cx + 0.1 * r, cy - 0.75 * r), c(235, 160, 30));
    draw_circle(cx - r * 0.95, cy + r * 0.2, r * 0.3, c(235, 160, 30));
    draw_circle(cx + r * 0.95, cy + r * 0.2, r * 0.3, c(235, 160, 30));
    draw_circle(cx, cy, r, kuning);
    draw_circle(cx, cy + r * 0.35, r * 0.6, c(255, 232, 160));
    draw_circle(cx - r * 0.38, cy - r * 0.22, r * 0.3, WHITE);
    draw_circle(cx + r * 0.38, cy - r * 0.22, r * 0.3, WHITE);
    let dy = if mood == 2 { r * 0.06 } else { 0.0 };
    draw_circle(cx - r * 0.38, cy - r * 0.2 + dy, r * 0.14, BLACK);
    draw_circle(cx + r * 0.38, cy - r * 0.2 + dy, r * 0.14, BLACK);
    draw_triangle(vec2(cx - 0.13 * r, cy), vec2(cx + 0.13 * r, cy), vec2(cx, cy + 0.2 * r), c(255, 120, 30));
    draw_circle(cx - r * 0.65, cy + r * 0.12, r * 0.12, Color::new(1.0, 0.45, 0.55, 0.6));
    draw_circle(cx + r * 0.65, cy + r * 0.12, r * 0.12, Color::new(1.0, 0.45, 0.55, 0.6));
    for k in 0..10 {
        let a1 = 0.15 * PI + k as f32 * 0.07 * PI;
        let a2 = a1 + 0.07 * PI;
        if mood == 2 {
            let (cx0, cy0, rr) = (cx, cy + r * 0.62, r * 0.22);
            draw_line(cx0 + rr * a1.cos(), cy0 - rr * a1.sin(), cx0 + rr * a2.cos(), cy0 - rr * a2.sin(), 3.0, c(120, 60, 20));
        } else {
            let (cx0, cy0, rr) = (cx, cy + r * 0.3, r * 0.26);
            draw_line(cx0 + rr * a1.cos(), cy0 + rr * a1.sin(), cx0 + rr * a2.cos(), cy0 + rr * a2.sin(), 3.0, c(120, 60, 20));
        }
    }
    draw_circle(cx - r * 0.3, cy + r * 1.0, r * 0.14, c(255, 120, 30));
    draw_circle(cx + r * 0.3, cy + r * 1.0, r * 0.14, c(255, 120, 30));
}

// ---------- Gambar lukisan ----------
fn ada_gambar(a: &Aset, k: &str) -> bool {
    a.gambar.contains_key(k) || BUILTIN.contains(&k)
}
fn cari_kata(a: &Aset, s: &str) -> Option<String> {
    for w in s.split(|ch: char| !ch.is_alphabetic()) {
        let w = w.to_lowercase();
        if !w.is_empty() && ada_gambar(a, &w) {
            return Some(w);
        }
    }
    None
}
fn lukis_gambar(a: &Aset, k: &str, cx: f32, cy: f32, s: f32) -> bool {
    if let Some(t) = a.gambar.get(k) {
        draw_texture_ex(
            t,
            cx - s / 2.0,
            cy - s / 2.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(s, s)), ..Default::default() },
        );
        return true;
    }
    lukis_kata(k, cx, cy, s)
}

fn lukis_kata(k: &str, cx: f32, cy: f32, s: f32) -> bool {
    let u = s / 100.0;
    macro_rules! bt {
        ($x:expr, $y:expr, $r:expr, $col:expr) => {
            draw_circle(cx + ($x) * u, cy + ($y) * u, ($r) * u, $col)
        };
    }
    macro_rules! sg {
        ($x:expr, $y:expr, $w:expr, $h:expr, $col:expr) => {
            draw_rectangle(cx + ($x) * u, cy + ($y) * u, ($w) * u, ($h) * u, $col)
        };
    }
    macro_rules! sk {
        ($a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr, $col:expr) => {
            draw_triangle(
                vec2(cx + ($a) * u, cy + ($b) * u),
                vec2(cx + ($c) * u, cy + ($d) * u),
                vec2(cx + ($e) * u, cy + ($f) * u),
                $col,
            )
        };
    }
    macro_rules! gr {
        ($a:expr, $b:expr, $c:expr, $d:expr, $t:expr, $col:expr) => {
            draw_line(cx + ($a) * u, cy + ($b) * u, cx + ($c) * u, cy + ($d) * u, ($t) * u, $col)
        };
    }
    let hitam = c(40, 40, 50);
    match k {
        "bola" => {
            bt!(0.0, 0.0, 46.0, hitam);
            bt!(0.0, 0.0, 43.0, WHITE);
            draw_poly(cx, cy, 5, 16.0 * u, -90.0, hitam);
            for n in 0..5 {
                let an = n as f32 * 2.0 * PI / 5.0 - PI / 2.0;
                gr!(an.cos() * 16.0, an.sin() * 16.0, an.cos() * 43.0, an.sin() * 43.0, 3.0, hitam);
            }
        }
        "bulan" => {
            bt!(0.0, 0.0, 48.0, c(25, 35, 95));
            bt!(-4.0, 0.0, 30.0, c(255, 223, 90));
            bt!(8.0, -6.0, 26.0, c(25, 35, 95));
            bt!(30.0, -30.0, 3.5, WHITE);
            bt!(-30.0, 32.0, 3.0, WHITE);
            bt!(33.0, 22.0, 2.5, WHITE);
        }
        "pisang" => {
            for n in 0..16 {
                let a1 = (25.0 + n as f32 * 8.0).to_radians();
                let a2 = (25.0 + (n + 1) as f32 * 8.0).to_radians();
                gr!(42.0 * a1.cos(), -12.0 + 36.0 * a1.sin(), 42.0 * a2.cos(), -12.0 + 36.0 * a2.sin(), 16.0, c(255, 215, 40));
            }
            bt!(38.0, 3.0, 6.0, c(110, 70, 20));
            bt!(-37.0, 4.0, 6.0, c(110, 70, 20));
        }
        "ayam" => {
            gr!(-8.0, 38.0, -8.0, 50.0, 3.0, c(255, 150, 30));
            gr!(10.0, 38.0, 10.0, 50.0, 3.0, c(255, 150, 30));
            bt!(0.0, 10.0, 30.0, c(255, 250, 240));
            bt!(-8.0, 14.0, 16.0, c(235, 230, 215));
            bt!(24.0, -22.0, 20.0, c(255, 250, 240));
            sk!(38.0, -26.0, 38.0, -14.0, 53.0, -20.0, c(255, 150, 30));
            bt!(18.0, -45.0, 7.0, c(230, 50, 50));
            bt!(26.0, -48.0, 7.0, c(230, 50, 50));
            bt!(33.0, -43.0, 6.0, c(230, 50, 50));
            bt!(40.0, -8.0, 5.0, c(230, 50, 50));
            bt!(30.0, -26.0, 3.5, hitam);
        }
        "kucing" => {
            sk!(-36.0, -5.0, -30.0, -46.0, -8.0, -28.0, c(240, 140, 50));
            sk!(36.0, -5.0, 30.0, -46.0, 8.0, -28.0, c(240, 140, 50));
            sk!(-30.0, -10.0, -28.0, -36.0, -14.0, -26.0, c(255, 170, 190));
            sk!(30.0, -10.0, 28.0, -36.0, 14.0, -26.0, c(255, 170, 190));
            bt!(0.0, 5.0, 38.0, c(250, 155, 60));
            bt!(-15.0, 0.0, 8.0, WHITE);
            bt!(15.0, 0.0, 8.0, WHITE);
            bt!(-15.0, 0.0, 4.0, hitam);
            bt!(15.0, 0.0, 4.0, hitam);
            sk!(-5.0, 12.0, 5.0, 12.0, 0.0, 19.0, c(255, 110, 140));
            for sy in [-2.0f32, 4.0] {
                gr!(-14.0, 16.0 + sy, -42.0, 12.0 + sy * 2.0, 1.5, hitam);
                gr!(14.0, 16.0 + sy, 42.0, 12.0 + sy * 2.0, 1.5, hitam);
            }
        }
        "ikan" => {
            sk!(24.0, 0.0, 50.0, -24.0, 50.0, 24.0, c(240, 100, 20));
            sk!(-14.0, -28.0, 10.0, -28.0, -2.0, -48.0, c(240, 100, 20));
            bt!(-6.0, 0.0, 32.0, c(255, 150, 40));
            gr!(6.0, -26.0, 6.0, 26.0, 4.0, c(255, 200, 90));
            bt!(-22.0, -6.0, 7.0, WHITE);
            bt!(-23.0, -6.0, 3.5, hitam);
            gr!(-37.0, 7.0, -29.0, 9.0, 2.0, hitam);
        }
        "buku" => {
            sg!(-34.0, -42.0, 70.0, 84.0, c(50, 110, 220));
            sg!(-34.0, -42.0, 12.0, 84.0, c(30, 70, 160));
            sg!(36.0, -38.0, 4.0, 76.0, c(250, 250, 235));
            sg!(-14.0, -28.0, 42.0, 24.0, WHITE);
            gr!(-8.0, -20.0, 20.0, -20.0, 3.0, c(50, 110, 220));
            gr!(-8.0, -11.0, 8.0, -11.0, 3.0, c(50, 110, 220));
        }
        "meja" => {
            sg!(-12.0, -28.0, 30.0, 16.0, c(220, 60, 60));
            sg!(-46.0, -12.0, 92.0, 12.0, c(150, 95, 40));
            sg!(-40.0, 0.0, 9.0, 44.0, c(120, 75, 30));
            sg!(31.0, 0.0, 9.0, 44.0, c(120, 75, 30));
        }
        "kerusi" => {
            sg!(-25.0, -42.0, 8.0, 58.0, c(150, 95, 40));
            sg!(-25.0, -42.0, 50.0, 8.0, c(150, 95, 40));
            sg!(-25.0, 5.0, 52.0, 10.0, c(170, 110, 50));
            sg!(-25.0, 15.0, 7.0, 32.0, c(120, 75, 30));
            sg!(20.0, 15.0, 7.0, 32.0, c(120, 75, 30));
        }
        "kasut" => {
            sg!(-40.0, -24.0, 34.0, 32.0, c(230, 70, 70));
            sg!(-40.0, 2.0, 84.0, 22.0, c(230, 70, 70));
            bt!(44.0, 13.0, 11.0, c(230, 70, 70));
            sg!(-44.0, 22.0, 92.0, 10.0, c(60, 60, 70));
            gr!(-34.0, -14.0, -12.0, -14.0, 2.5, WHITE);
            gr!(-34.0, -4.0, -8.0, -4.0, 2.5, WHITE);
            gr!(-30.0, 8.0, 0.0, 8.0, 2.5, WHITE);
        }
        "payung" => {
            for n in 0..6 {
                let a1 = PI + n as f32 * PI / 6.0;
                let a2 = a1 + PI / 6.0;
                let col = if n % 2 == 0 { c(230, 60, 60) } else { c(255, 205, 50) };
                sk!(0.0, -5.0, 46.0 * a1.cos(), -5.0 + 46.0 * a1.sin(), 46.0 * a2.cos(), -5.0 + 46.0 * a2.sin(), col);
            }
            gr!(0.0, -5.0, 0.0, 40.0, 4.0, c(110, 70, 30));
            gr!(0.0, 40.0, 9.0, 40.0, 4.0, c(110, 70, 30));
        }
        "bunga" => {
            sg!(-2.0, 8.0, 4.0, 42.0, c(60, 160, 70));
            sk!(2.0, 30.0, 26.0, 18.0, 4.0, 40.0, c(70, 180, 80));
            for n in 0..6 {
                let an = n as f32 * PI / 3.0;
                bt!(22.0 * an.cos(), -14.0 + 22.0 * an.sin(), 14.0, c(255, 120, 170));
            }
            bt!(0.0, -14.0, 12.0, c(255, 210, 50));
        }
        "pokok" => {
            sg!(-8.0, 8.0, 16.0, 42.0, c(130, 85, 40));
            bt!(-22.0, 0.0, 22.0, c(50, 160, 70));
            bt!(22.0, 0.0, 22.0, c(50, 160, 70));
            bt!(0.0, -18.0, 30.0, c(70, 185, 90));
        }
        "rumah" => {
            sg!(-35.0, -5.0, 70.0, 50.0, c(250, 225, 170));
            sk!(-46.0, -5.0, 46.0, -5.0, 0.0, -46.0, c(220, 70, 60));
            sg!(-8.0, 18.0, 16.0, 27.0, c(130, 85, 40));
            sg!(12.0, 4.0, 16.0, 16.0, c(150, 210, 255));
            sg!(-28.0, 4.0, 14.0, 14.0, c(150, 210, 255));
        }
        "sekolah" => {
            sg!(-46.0, -6.0, 92.0, 52.0, c(255, 215, 90));
            sg!(-50.0, -12.0, 100.0, 8.0, c(220, 70, 60));
            sg!(-14.0, -34.0, 28.0, 26.0, c(255, 170, 70));
            gr!(0.0, -34.0, 0.0, -50.0, 2.0, hitam);
            sk!(0.0, -50.0, 0.0, -40.0, 14.0, -45.0, c(230, 50, 50));
            sg!(-8.0, 20.0, 16.0, 26.0, c(130, 85, 40));
            sg!(-38.0, 6.0, 14.0, 14.0, c(150, 210, 255));
            sg!(24.0, 6.0, 14.0, 14.0, c(150, 210, 255));
        }
        "lembu" => {
            sk!(-24.0, -14.0, -34.0, -40.0, -12.0, -26.0, c(240, 225, 190));
            sk!(24.0, -14.0, 34.0, -40.0, 12.0, -26.0, c(240, 225, 190));
            bt!(-36.0, -6.0, 10.0, c(250, 250, 250));
            bt!(36.0, -6.0, 10.0, c(250, 250, 250));
            bt!(0.0, 4.0, 32.0, WHITE);
            bt!(-14.0, -8.0, 10.0, hitam);
            bt!(0.0, 26.0, 18.0, c(255, 170, 190));
            bt!(-7.0, 26.0, 3.0, c(150, 70, 90));
            bt!(7.0, 26.0, 3.0, c(150, 70, 90));
            bt!(-12.0, 2.0, 3.5, hitam);
            bt!(14.0, 2.0, 3.5, hitam);
        }
        "api" => {
            bt!(0.0, 22.0, 28.0, c(235, 60, 40));
            sk!(-26.0, 15.0, 26.0, 15.0, 0.0, -46.0, c(235, 60, 40));
            bt!(0.0, 28.0, 18.0, c(255, 150, 40));
            sk!(-17.0, 24.0, 17.0, 24.0, 0.0, -18.0, c(255, 150, 40));
            bt!(0.0, 32.0, 9.0, c(255, 225, 80));
        }
        "baju" => {
            sg!(-26.0, -30.0, 52.0, 70.0, c(60, 140, 235));
            sk!(-26.0, -30.0, -50.0, -8.0, -26.0, 2.0, c(60, 140, 235));
            sk!(26.0, -30.0, 50.0, -8.0, 26.0, 2.0, c(60, 140, 235));
            sk!(-10.0, -30.0, 10.0, -30.0, 0.0, -16.0, WHITE);
            bt!(0.0, 4.0, 3.5, WHITE);
            bt!(0.0, 18.0, 3.5, WHITE);
        }
        "pensel" => {
            sg!(-40.0, -10.0, 70.0, 20.0, c(255, 215, 40));
            sk!(30.0, -10.0, 30.0, 10.0, 48.0, 0.0, c(240, 205, 160));
            sk!(41.0, -3.0, 41.0, 3.0, 48.0, 0.0, hitam);
            sg!(-38.0, -10.0, 6.0, 20.0, c(170, 170, 180));
            sg!(-48.0, -10.0, 10.0, 20.0, c(255, 130, 160));
        }
        "epal" => {
            sg!(-2.0, -38.0, 4.0, 16.0, c(110, 70, 30));
            sk!(2.0, -30.0, 24.0, -42.0, 14.0, -22.0, c(60, 180, 80));
            bt!(-13.0, 6.0, 25.0, c(225, 40, 50));
            bt!(13.0, 6.0, 25.0, c(225, 40, 50));
            bt!(0.0, 16.0, 26.0, c(225, 40, 50));
            bt!(-18.0, -4.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.45));
        }
        "air" => {
            sk!(-24.0, 8.0, 24.0, 8.0, 0.0, -42.0, c(60, 160, 245));
            bt!(0.0, 18.0, 26.0, c(60, 160, 245));
            bt!(-10.0, 12.0, 6.0, Color::new(1.0, 1.0, 1.0, 0.5));
        }
        "burung" => {
            sk!(-26.0, 6.0, -50.0, -2.0, -50.0, 24.0, c(30, 90, 190));
            bt!(0.0, 8.0, 28.0, c(70, 150, 245));
            bt!(22.0, -14.0, 17.0, c(70, 150, 245));
            sk!(36.0, -16.0, 36.0, -8.0, 52.0, -12.0, c(255, 170, 30));
            bt!(27.0, -17.0, 3.0, hitam);
            bt!(-6.0, 10.0, 16.0, c(40, 110, 210));
            gr!(-4.0, 34.0, -4.0, 46.0, 3.0, c(255, 150, 30));
            gr!(8.0, 34.0, 8.0, 46.0, 3.0, c(255, 150, 30));
        }
        "kereta" => {
            sg!(-46.0, 0.0, 92.0, 24.0, c(230, 60, 60));
            sg!(-26.0, -22.0, 52.0, 24.0, c(230, 60, 60));
            sg!(-20.0, -17.0, 18.0, 15.0, c(170, 225, 255));
            sg!(2.0, -17.0, 18.0, 15.0, c(170, 225, 255));
            bt!(-26.0, 28.0, 12.0, hitam);
            bt!(26.0, 28.0, 12.0, hitam);
            bt!(-26.0, 28.0, 5.0, c(200, 200, 210));
            bt!(26.0, 28.0, 5.0, c(200, 200, 210));
        }
        "kapal" => {
            sk!(-48.0, 15.0, 48.0, 15.0, 34.0, 36.0, c(150, 95, 40));
            sk!(-48.0, 15.0, 34.0, 36.0, -34.0, 36.0, c(150, 95, 40));
            gr!(0.0, -44.0, 0.0, 15.0, 3.0, c(90, 60, 30));
            sk!(3.0, -42.0, 3.0, 11.0, 38.0, 11.0, WHITE);
            sk!(-3.0, -32.0, -3.0, 11.0, -30.0, 11.0, c(255, 235, 150));
            sg!(-50.0, 34.0, 100.0, 14.0, c(80, 170, 240));
            for n in 0..5 {
                bt!(-40.0 + n as f32 * 20.0, 34.0, 8.0, c(80, 170, 240));
            }
        }
        "anggur" => {
            sg!(-2.0, -44.0, 4.0, 26.0, c(110, 70, 30));
            sk!(2.0, -40.0, 26.0, -48.0, 18.0, -28.0, c(60, 180, 80));
            for (x, y) in [(-22.0f32, -10.0f32), (0.0, -10.0), (22.0, -10.0), (-11.0, 10.0), (11.0, 10.0), (0.0, 30.0)] {
                bt!(x, y, 12.0, c(140, 70, 190));
                bt!(x - 4.0, y - 4.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.5));
            }
        }
        "topi" => {
            for n in 0..8 {
                let a1 = PI + n as f32 * PI / 8.0;
                let a2 = a1 + PI / 8.0;
                sk!(0.0, 12.0, 38.0 * a1.cos(), 12.0 + 38.0 * a1.sin(), 38.0 * a2.cos(), 12.0 + 38.0 * a2.sin(), c(60, 130, 230));
            }
            sg!(-38.0, 10.0, 90.0, 8.0, c(40, 90, 180));
            bt!(0.0, -26.0, 5.0, c(255, 205, 50));
        }
        "nasi" => {
            bt!(0.0, -6.0, 30.0, WHITE);
            for n in 0..8 {
                let a1 = n as f32 * PI / 8.0;
                let a2 = a1 + PI / 8.0;
                sk!(0.0, 0.0, 44.0 * a1.cos(), 44.0 * a1.sin(), 44.0 * a2.cos(), 44.0 * a2.sin(), c(80, 160, 235));
            }
            sg!(-46.0, -4.0, 92.0, 7.0, c(50, 120, 200));
        }
        "susu" => {
            sg!(-26.0, -38.0, 52.0, 80.0, c(200, 230, 250));
            sg!(-21.0, -22.0, 42.0, 60.0, WHITE);
            sg!(-26.0, -38.0, 52.0, 6.0, c(150, 195, 235));
            bt!(0.0, 8.0, 6.0, c(255, 190, 200));
        }
        _ => return false,
    }
    true
}

// ---------- Kemajuan ----------
fn muat() -> (String, Vec<u8>) {
    let mut v = vec![0u8; KEMAHIRAN.len()];
    let mut nama = String::new();
    if let Ok(s) = fs::read_to_string(FAIL) {
        let mut baris = s.lines();
        nama = baris.next().unwrap_or("").trim().to_string();
        for (i, ch) in baris.next().unwrap_or("").chars().take(v.len()).enumerate() {
            v[i] = ch.to_digit(10).unwrap_or(0).min(3) as u8;
        }
    }
    (nama, v)
}
fn simpan(nama: &str, prog: &[u8]) {
    let d: String = prog.iter().map(|n| char::from(b'0' + n)).collect();
    let _ = fs::write(FAIL, format!("{}\n{}\n", nama, d));
}

// ---------- Sesi permainan ----------
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Tunggu,
    Betul,
    Gagal,
}
enum Skrin {
    Nama,
    Menu,
    Main,
    Hasil,
}
struct Sesi {
    idx: Option<usize>,
    qs: Vec<&'static Soalan>,
    no: usize,
    skor: usize,
    cuba: u8,
    pil: Vec<(&'static str, bool)>,
    salah: [bool; 3],
    status: Status,
    getar: f32,
    bintang: u8,
}
struct App {
    nama: String,
    prog: Vec<u8>,
    input: String,
    sesi: Option<Sesi>,
    hasil_t: f32,
    zarah: Vec<Zarah>,
}

fn muat_soalan(s: &mut Sesi) {
    let q = s.qs[s.no];
    s.pil = vec![(q.1[0], true), (q.1[1], false), (q.1[2], false)];
    s.pil.shuffle();
    s.cuba = 0;
    s.salah = [false; 3];
    s.status = Status::Tunggu;
    s.getar = 0.0;
}
fn mula_sesi(idx: Option<usize>) -> Sesi {
    let mut qs: Vec<&'static Soalan> = match idx {
        Some(i) => KEMAHIRAN[i].soalan.iter().collect(),
        None => KEMAHIRAN.iter().flat_map(|k| k.soalan.iter()).collect(),
    };
    qs.shuffle();
    if idx.is_none() {
        qs.truncate(10);
    }
    let mut s = Sesi {
        idx,
        qs,
        no: 0,
        skor: 0,
        cuba: 0,
        pil: Vec::new(),
        salah: [false; 3],
        status: Status::Tunggu,
        getar: 0.0,
        bintang: 0,
    };
    muat_soalan(&mut s);
    s
}
fn ganjaran(skor: usize, jumlah: usize) -> u8 {
    match skor * 100 / jumlah.max(1) {
        100 => 3,
        80..=99 => 2,
        60..=79 => 1,
        _ => 0,
    }
}

// ---------- Skrin: nama ----------
fn skrin_nama(a: &Aset, app: &mut App, i: Inp) -> Option<Skrin> {
    while let Some(ch) = get_char_pressed() {
        if (ch.is_alphanumeric() || ch == ' ') && app.input.chars().count() < 14 {
            app.input.push(ch);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        app.input.pop();
    }
    maskot(W / 2.0, 150.0, 70.0, 1, i.t);
    teks_tengah(a, "Selamat datang!", W / 2.0, 290.0, 56, c(20, 50, 130));
    teks_tengah(a, "Siapa nama kamu?", W / 2.0, 340.0, 36, c(20, 50, 130));
    kotak_bayang(300.0, 370.0, 400.0, 70.0, 20.0, WHITE);
    let kursor = if (i.t * 2.0) as i32 % 2 == 0 { "|" } else { "" };
    teks_tengah(a, &format!("{}{}", app.input, kursor), W / 2.0, 418.0, 40, c(40, 40, 90));
    let ok = !app.input.trim().is_empty();
    let klik = butang(a, i, 400.0, 480.0, 200.0, 70.0, "Mula!", if ok { c(60, 190, 100) } else { c(160, 170, 190) }, 40);
    if ok && (klik || is_key_pressed(KeyCode::Enter)) {
        app.nama = app.input.trim().to_string();
        simpan(&app.nama, &app.prog);
        return Some(Skrin::Menu);
    }
    None
}

// ---------- Skrin: menu ----------
fn warna_kumpulan(idx: usize) -> Color {
    let pal = [c(255, 140, 66), c(66, 190, 110), c(150, 100, 230), c(50, 150, 240), c(240, 100, 160)];
    let g = KUMPULAN.iter().filter(|g| g.0 <= idx).count().max(1) - 1;
    pal[g.min(4)]
}
fn skrin_menu(a: &Aset, app: &mut App, i: Inp) -> Option<Skrin> {
    teks(a, &format!("Hai, {}!", app.nama), 24.0, 50.0, 44, c(20, 50, 130));
    teks(a, "Pilih satu kemahiran untuk bermain", 24.0, 84.0, 24, c(30, 70, 150));
    let jumlah: u32 = app.prog.iter().map(|&n| n as u32).sum();
    lukis_bintang(850.0, 48.0, 26.0, c(255, 205, 30));
    teks(a, &format!("{}/{}", jumlah, app.prog.len() * 3), 885.0, 58.0, 36, c(20, 50, 130));
    let mut pilih = None;
    for n in 0..KEMAHIRAN.len() {
        let (row, col) = (n / 6, n % 6);
        let (x, y, w, h) = (20.0 + col as f32 * 160.0, 100.0 + row as f32 * 96.0, 152.0, 88.0);
        let hov = dalam(i, x, y, w, h);
        let dy = if hov { -3.0 } else { 0.0 };
        let wc = warna_kumpulan(n);
        kotak(x, y + 5.0 + dy, w, h, 16.0, gelap(wc));
        kotak(x, y + dy, w, h, 16.0, wc);
        draw_circle(x + 22.0, y + dy + 22.0, 15.0, WHITE);
        teks_tengah(a, &format!("{}", n + 1), x + 22.0, y + dy + 29.0, 22, gelap(wc));
        baris_bintang(x + w - 34.0, y + dy + 22.0, 9.0, 20.0, app.prog[n]);
        for (li, b) in bungkus(a, KEMAHIRAN[n].nama, w - 16.0, 15).iter().take(3).enumerate() {
            teks(a, b, x + 8.0, y + dy + 52.0 + li as f32 * 15.0, 15, WHITE);
        }
        if hov && i.klik {
            pilih = Some(n);
        }
    }
    let (x, y, w, h) = (340.0, 580.0, 632.0, 88.0);
    let hov = dalam(i, x, y, w, h);
    let dy = if hov { -3.0 } else { 0.0 };
    kotak(x, y + 5.0 + dy, w, h, 16.0, c(180, 120, 0));
    kotak(x, y + dy, w, h, 16.0, c(255, 190, 30));
    lukis_bintang(x + 50.0, y + dy + 44.0, 28.0, WHITE);
    teks(a, "CABARAN CAMPURAN", x + 100.0, y + dy + 42.0, 36, WHITE);
    teks(a, "10 soalan rawak dari semua kemahiran", x + 100.0, y + dy + 68.0, 20, WHITE);
    if hov && i.klik {
        app.sesi = Some(mula_sesi(None));
        return Some(Skrin::Main);
    }
    if let Some(n) = pilih {
        app.sesi = Some(mula_sesi(Some(n)));
        return Some(Skrin::Main);
    }
    None
}

// ---------- Skrin: soalan ----------
fn skrin_main(a: &Aset, app: &mut App, i: Inp) -> Option<Skrin> {
    let s = app.sesi.as_mut()?;
    let soal = s.qs[s.no];
    s.getar = (s.getar - i.dt * 2.0).max(0.0);

    // Pengepala
    draw_rectangle(0.0, 0.0, W, 64.0, c(40, 90, 200));
    let tajuk = match s.idx {
        Some(ix) => format!("{}. {}", ix + 1, KEMAHIRAN[ix].nama),
        None => "Cabaran Campuran".to_string(),
    };
    let arahan = match s.idx {
        Some(ix) => KEMAHIRAN[ix].arahan,
        None => "Pilih jawapan yang betul.",
    };
    teks_tengah(a, &tajuk, W / 2.0, 42.0, muat_saiz(a, &tajuk, 520.0, 32), WHITE);
    for n in 0..s.qs.len() {
        let x = W - 24.0 - (s.qs.len() - n) as f32 * 22.0 + 11.0;
        let col = if n < s.no { c(90, 220, 130) } else if n == s.no { c(255, 215, 60) } else { Color::new(1.0, 1.0, 1.0, 0.5) };
        draw_circle(x, 32.0, 8.0, col);
    }
    if butang(a, i, 14.0, 12.0, 120.0, 40.0, "< Menu", c(255, 150, 50), 24) {
        return Some(Skrin::Menu);
    }

    // Kad soalan
    kotak_bayang(40.0, 80.0, 920.0, 220.0, 28.0, WHITE);
    teks(a, arahan, 64.0, 108.0, 20, c(120, 130, 160));
    let kata = cari_kata(a, soal.0);
    let (tcx, maks) = if kata.is_some() { (600.0, 690.0) } else { (500.0, 840.0) };
    if let Some(k) = &kata {
        draw_circle(160.0, 205.0, 80.0, c(255, 244, 205));
        lukis_gambar(a, k, 160.0, 205.0, 130.0);
    }
    let n = soal.0.chars().count();
    let saiz = if n > 70 { 28 } else if n > 40 { 34 } else { 46 };
    teks_blok(a, soal.0, tcx, 210.0, maks, saiz, c(40, 40, 90));

    // Butang jawapan
    let pal = [c(255, 150, 50), c(70, 150, 255), c(175, 105, 235)];
    let status = s.status;
    let mut diklik: Option<usize> = None;
    for k in 0..3 {
        let (opt, betul) = s.pil[k];
        let (bx, by, bw, bh) = (40.0 + k as f32 * 313.0, 325.0, 293.0, 170.0);
        let reveal = betul && status != Status::Tunggu;
        let salah = s.salah[k];
        let base = if reveal { c(60, 195, 100) } else if salah { c(215, 85, 85) } else { pal[k] };
        let hov = status == Status::Tunggu && !salah && dalam(i, bx, by, bw, bh);
        let dx = if salah { (i.t * 50.0).sin() * s.getar * 10.0 } else { 0.0 };
        let dy = if hov { -4.0 } else { 0.0 };
        let (x, y) = (bx + dx, by + dy);
        kotak(x, y + 7.0, bw, bh, 26.0, gelap(base));
        kotak(x, y, bw, bh, 26.0, base);
        let kunci = opt.to_lowercase();
        if ada_gambar(a, kunci.trim()) {
            draw_circle(x + bw / 2.0, y + 66.0, 50.0, WHITE);
            lukis_gambar(a, kunci.trim(), x + bw / 2.0, y + 66.0, 84.0);
            let z = muat_saiz(a, opt, bw - 24.0, 40);
            teks_tengah(a, opt, x + bw / 2.0, y + bh - 20.0, z, WHITE);
        } else {
            let z = muat_saiz(a, opt, bw - 30.0, 56);
            if lebar(a, opt, z) > bw - 30.0 {
                teks_blok(a, opt, x + bw / 2.0, y + bh / 2.0, bw - 30.0, 26, WHITE);
            } else {
                teks_tengah(a, opt, x + bw / 2.0, y + bh / 2.0 + z as f32 * 0.32, z, WHITE);
            }
        }
        if reveal {
            draw_circle(x + bw - 26.0, y + 26.0, 18.0, WHITE);
            draw_line(x + bw - 35.0, y + 26.0, x + bw - 27.0, y + 34.0, 5.0, c(40, 170, 80));
            draw_line(x + bw - 27.0, y + 34.0, x + bw - 15.0, y + 17.0, 5.0, c(40, 170, 80));
        } else if salah {
            draw_circle(x + bw - 26.0, y + 26.0, 18.0, WHITE);
            draw_line(x + bw - 34.0, y + 18.0, x + bw - 18.0, y + 34.0, 5.0, c(200, 50, 50));
            draw_line(x + bw - 18.0, y + 18.0, x + bw - 34.0, y + 34.0, 5.0, c(200, 50, 50));
        }
        if hov && i.klik {
            diklik = Some(k);
        }
    }
    if let Some(k) = diklik {
        if s.pil[k].1 {
            s.status = Status::Betul;
            if s.cuba == 0 {
                s.skor += 1;
            }
            letus(&mut app.zarah, 40.0 + k as f32 * 313.0 + 146.0, 325.0, 70);
        } else {
            s.cuba += 1;
            s.salah[k] = true;
            s.getar = 1.0;
            if s.cuba >= 2 {
                s.status = Status::Gagal;
            }
        }
    }

    // Maskot dan mesej
    let mood = match s.status {
        Status::Betul => 1,
        Status::Gagal => 2,
        Status::Tunggu => if s.cuba > 0 { 2 } else { 0 },
    };
    maskot(100.0, 590.0, 55.0, mood, i.t);
    let betul_teks = s.pil.iter().find(|p| p.1).map(|p| p.0).unwrap_or("");
    let mesej = match (s.status, s.cuba) {
        (Status::Betul, _) => ["Betul! Hebat sekali!", "Pandainya kamu!", "Tahniah! Betul!"][s.no % 3].to_string(),
        (Status::Gagal, _) => format!("Jawapan betul: {}. Kita belajar bersama!", betul_teks),
        (Status::Tunggu, 0) => "Pilih jawapan yang betul!".to_string(),
        (Status::Tunggu, _) => "Tidak mengapa. Cuba lagi!".to_string(),
    };
    kotak(180.0, 548.0, 490.0, 84.0, 24.0, WHITE);
    draw_triangle(vec2(182.0, 580.0), vec2(182.0, 604.0), vec2(160.0, 592.0), WHITE);
    teks_blok(a, &mesej, 425.0, 590.0, 450.0, muat_saiz(a, &mesej, 450.0, 30), c(40, 40, 90));

    // Seterusnya
    if s.status != Status::Tunggu {
        let akhir = s.no + 1 >= s.qs.len();
        let label = if akhir { "Lihat Skor" } else { "Seterusnya >" };
        let lanjut = butang(a, i, 700.0, 552.0, 260.0, 80.0, label, c(60, 190, 100), 36)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space);
        if lanjut {
            s.no += 1;
            if s.no >= s.qs.len() {
                let b = ganjaran(s.skor, s.qs.len());
                s.bintang = b;
                if let Some(ix) = s.idx {
                    if b > app.prog[ix] {
                        app.prog[ix] = b;
                        simpan(&app.nama, &app.prog);
                    }
                }
                app.hasil_t = 0.0;
                return Some(Skrin::Hasil);
            }
            muat_soalan(s);
        }
    }
    None
}

// ---------- Skrin: keputusan ----------
fn skrin_hasil(a: &Aset, app: &mut App, i: Inp) -> Option<Skrin> {
    app.hasil_t += i.dt;
    let (skor, jumlah, b, idx) = {
        let s = app.sesi.as_ref()?;
        (s.skor, s.qs.len(), s.bintang, s.idx)
    };
    if app.hasil_t < i.dt * 1.5 && b > 0 {
        for k in 0..3 {
            letus(&mut app.zarah, 250.0 + k as f32 * 250.0, 330.0, 60);
        }
    }
    kotak_bayang(120.0, 60.0, 760.0, 560.0, 40.0, WHITE);
    teks_tengah(a, &format!("Tahniah, {}!", app.nama), W / 2.0, 130.0, 52, c(20, 50, 130));
    for k in 0..3 {
        let kecil = ((app.hasil_t - k as f32 * 0.4) / 0.3).clamp(0.0, 1.0);
        let r = 58.0 * kecil;
        let col = if (k as u8) < b { c(255, 205, 30) } else { c(215, 220, 235) };
        lukis_bintang(W / 2.0 + (k as f32 - 1.0) * 170.0, 250.0, r, col);
    }
    teks_tengah(a, &format!("Skor: {} / {}", skor, jumlah), W / 2.0, 380.0, 48, c(40, 40, 90));
    let msg = match b {
        3 => "Wah, sangat bagus! Kamu juara!",
        2 => "Bagus! Sikit lagi dapat tiga bintang!",
        1 => "Baik! Mari cuba lagi untuk lebih bintang.",
        _ => "Jangan putus asa. Setiap kali cuba, kamu makin pandai!",
    };
    teks_blok(a, msg, W / 2.0, 440.0, 640.0, 30, c(80, 90, 130));
    if butang(a, i, 200.0, 500.0, 260.0, 80.0, "Main Lagi", c(255, 150, 50), 36) {
        app.sesi = Some(mula_sesi(idx));
        return Some(Skrin::Main);
    }
    if butang(a, i, 540.0, 500.0, 260.0, 80.0, "Menu", c(70, 150, 255), 36) {
        return Some(Skrin::Menu);
    }
    None
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let aset = Aset { font: muat_fon().await, gambar: muat_galeri().await };
    let (nama, prog) = muat();
    let mut skrin = if nama.is_empty() { Skrin::Nama } else { Skrin::Menu };
    let mut app = App { nama, prog, input: String::new(), sesi: None, hasil_t: 0.0, zarah: Vec::new() };

    loop {
        let (mx, my) = mouse_position();
        let i = Inp { mx, my, klik: is_mouse_button_pressed(MouseButton::Left), t: get_time() as f32, dt: get_frame_time() };
        latar(i.t);
        let seterusnya = match skrin {
            Skrin::Nama => skrin_nama(&aset, &mut app, i),
            Skrin::Menu => skrin_menu(&aset, &mut app, i),
            Skrin::Main => skrin_main(&aset, &mut app, i),
            Skrin::Hasil => skrin_hasil(&aset, &mut app, i),
        };
        if let Some(n) = seterusnya {
            skrin = n;
        }
        kemas_zarah(&mut app.zarah, i.dt);
        next_frame().await;
    }
}
