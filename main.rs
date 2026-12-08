//! BELAJAR BAHASA MELAYU - Permainan pendidikan untuk murid pemulihan
//! 32 kemahiran, 5 soalan setiap kemahiran, ganjaran bintang (1-3).
//! Hanya guna pustaka standard Rust. Jalankan: cargo run --release

use std::fs;
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

const FAIL_KEMAJUAN: &str = "kemajuan.txt";

// ---------- Penjana nombor rawak ringkas (xorshift) ----------
struct Rng(u64);
impl Rng {
    fn new() -> Self {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(42);
        Rng(n | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

// ---------- Struktur data ----------
// Soalan: (teks soalan, [jawapan betul, salah, salah])  -> pilihan diacak semasa bermain
type Soalan = (&'static str, [&'static str; 3]);

struct Kemahiran {
    nama: &'static str,
    arahan: &'static str,
    soalan: &'static [Soalan],
}

macro_rules! k {
    ($n:expr, $a:expr, [$(($p:expr, [$x:expr, $y:expr, $z:expr])),* $(,)?]) => {
        Kemahiran { nama: $n, arahan: $a, soalan: &[$(($p, [$x, $y, $z])),*] }
    };
}

// ---------- 32 KEMAHIRAN ----------
static KEMAHIRAN: &[Kemahiran] = &[
    // A. HURUF DAN BUNYI (1-6)
    k!("Mengenal huruf kecil", "Cari huruf yang sama.", [
        ("Cari huruf: b", ["b", "d", "p"]),
        ("Cari huruf: m", ["m", "n", "w"]),
        ("Cari huruf: p", ["p", "q", "b"]),
        ("Cari huruf: u", ["u", "n", "v"]),
        ("Cari huruf: s", ["s", "z", "c"]),
    ]),
    k!("Mengenal huruf besar", "Cari huruf besar yang sama.", [
        ("Cari huruf: R", ["R", "P", "B"]),
        ("Cari huruf: M", ["M", "N", "W"]),
        ("Cari huruf: G", ["G", "C", "Q"]),
        ("Cari huruf: K", ["K", "X", "H"]),
        ("Cari huruf: D", ["D", "O", "P"]),
    ]),
    k!("Padanan huruf besar dan kecil", "Padankan huruf kecil dengan huruf besar.", [
        ("Huruf besar bagi 'a'?", ["A", "E", "O"]),
        ("Huruf besar bagi 'h'?", ["H", "N", "K"]),
        ("Huruf besar bagi 't'?", ["T", "L", "F"]),
        ("Huruf besar bagi 'j'?", ["J", "I", "L"]),
        ("Huruf besar bagi 'y'?", ["Y", "V", "X"]),
    ]),
    k!("Mengenal huruf vokal", "Vokal ialah a, e, i, o, u.", [
        ("Yang manakah huruf vokal?", ["e", "b", "k"]),
        ("Yang manakah huruf vokal?", ["u", "m", "t"]),
        ("Yang manakah huruf vokal?", ["a", "r", "s"]),
        ("Yang manakah huruf vokal?", ["i", "d", "l"]),
        ("Yang manakah huruf vokal?", ["o", "p", "n"]),
    ]),
    k!("Mengenal huruf konsonan", "Konsonan bukan a, e, i, o, u.", [
        ("Yang manakah huruf konsonan?", ["m", "a", "i"]),
        ("Yang manakah huruf konsonan?", ["k", "e", "u"]),
        ("Yang manakah huruf konsonan?", ["s", "o", "a"]),
        ("Yang manakah huruf konsonan?", ["t", "i", "e"]),
        ("Yang manakah huruf konsonan?", ["l", "u", "o"]),
    ]),
    k!("Bunyi awal perkataan", "Dengar bunyi pertama perkataan.", [
        ("Bunyi awal 'pisang'?", ["p", "b", "s"]),
        ("Bunyi awal 'kucing'?", ["k", "g", "t"]),
        ("Bunyi awal 'meja'?", ["m", "n", "j"]),
        ("Bunyi awal 'lembu'?", ["l", "r", "b"]),
        ("Bunyi awal 'ayam'?", ["a", "y", "m"]),
    ]),
    // B. SUKU KATA DAN PERKATAAN (7-12)
    k!("Suku kata V", "Suku kata V hanya ada vokal.", [
        ("Pilih suku kata yang hanya ada vokal.", ["a", "ba", "ma"]),
        ("Pilih suku kata yang hanya ada vokal.", ["i", "ti", "si"]),
        ("Pilih suku kata yang hanya ada vokal.", ["u", "bu", "tu"]),
        ("Pilih suku kata yang hanya ada vokal.", ["e", "be", "me"]),
        ("Pilih suku kata yang hanya ada vokal.", ["o", "po", "ko"]),
    ]),
    k!("Suku kata KV", "Gabungkan konsonan dan vokal.", [
        ("b + a = ?", ["ba", "ab", "bi"]),
        ("m + i = ?", ["mi", "im", "ma"]),
        ("k + u = ?", ["ku", "uk", "ka"]),
        ("s + o = ?", ["so", "os", "su"]),
        ("t + e = ?", ["te", "et", "ti"]),
    ]),
    k!("Gabung suku kata KV + KV", "Gabungkan dua suku kata.", [
        ("ba + tu = ?", ["batu", "tubu", "buta"]),
        ("ka + ki = ?", ["kaki", "kika", "kiak"]),
        ("bu + ku = ?", ["buku", "kubu", "kuba"]),
        ("me + ja = ?", ["meja", "jame", "mejo"]),
        ("ma + ta = ?", ["mata", "tama", "mati"]),
    ]),
    k!("Suku kata KVK", "Konsonan + vokal + konsonan.", [
        ("b + a + s = ?", ["bas", "sab", "bis"]),
        ("t + i + n = ?", ["tin", "nit", "tan"]),
        ("k + o + t = ?", ["kot", "tok", "kat"]),
        ("m + a + t = ?", ["mat", "tam", "met"]),
        ("l + a + p = ?", ["lap", "pal", "lip"]),
    ]),
    k!("Perkataan V + KV", "Suku kata pertama ialah vokal.", [
        ("i + bu = ?", ["ibu", "bui", "iba"]),
        ("a + da = ?", ["ada", "daa", "adu"]),
        ("a + ku = ?", ["aku", "kua", "ako"]),
        ("u + bi = ?", ["ubi", "biu", "ubu"]),
        ("a + pi = ?", ["api", "pia", "apu"]),
    ]),
    k!("Perkataan KV + KVK", "Gabungkan suku kata terbuka dan tertutup.", [
        ("ta + man = ?", ["taman", "manta", "tamin"]),
        ("ba + sah = ?", ["basah", "sabah", "bisah"]),
        ("pa + sir = ?", ["pasir", "sirpa", "pusir"]),
        ("bu + lan = ?", ["bulan", "lanbu", "bulin"]),
        ("ka + pal = ?", ["kapal", "palka", "kopal"]),
    ]),
    // C. BUNYI KHAS DAN EJAAN (13-18)
    k!("Vokal berganding (ai, au, oi)", "Dua vokal dibunyikan bersama.", [
        ("'pantai' berakhir dengan?", ["ai", "au", "oi"]),
        ("'pisau' berakhir dengan?", ["au", "ai", "oi"]),
        ("'amboi' berakhir dengan?", ["oi", "ai", "au"]),
        ("'sungai' berakhir dengan?", ["ai", "au", "oi"]),
        ("'kerbau' berakhir dengan?", ["au", "oi", "ai"]),
    ]),
    k!("Perkataan berdigraf", "Digraf: ng, ny, sy, kh, gh.", [
        ("Pilih perkataan yang ada 'ng'.", ["bunga", "bola", "meja"]),
        ("Pilih perkataan yang ada 'ny'.", ["nyamuk", "nasi", "nenek"]),
        ("Pilih perkataan yang ada 'sy'.", ["syukur", "sabun", "susu"]),
        ("Pilih perkataan yang ada 'kh'.", ["khemah", "kuda", "kaki"]),
        ("Pilih perkataan yang ada 'gh'.", ["ghaib", "gigi", "gula"]),
    ]),
    k!("Lengkapkan digraf", "Pilih digraf yang betul.", [
        ("bu__a (bunga)", ["ng", "ny", "gh"]),
        ("__amuk (nyamuk)", ["ny", "ng", "sy"]),
        ("pisa__ (pisang)", ["ng", "ny", "kh"]),
        ("__ukur (syukur)", ["sy", "ng", "ny"]),
        ("__emah (khemah)", ["kh", "ng", "ny"]),
    ]),
    k!("Konsonan bergabung", "Dua konsonan berdekatan: tr, pl, kr, gr, st.", [
        ("Pilih perkataan berawalan 'tr'.", ["trak", "batu", "tali"]),
        ("Pilih perkataan berawalan 'pl'.", ["plat", "pasu", "pagi"]),
        ("Pilih perkataan berawalan 'kr'.", ["kraf", "kuda", "kaki"]),
        ("Pilih perkataan berawalan 'gr'.", ["gram", "gula", "gigi"]),
        ("Pilih perkataan berawalan 'st'.", ["stor", "sapu", "susu"]),
    ]),
    k!("Eja perkataan (susun huruf)", "Susun huruf menjadi perkataan.", [
        ("Susun: a - k - k - i", ["kaki", "kika", "kiak"]),
        ("Susun: u - b - k - u", ["buku", "kubu", "ubku"]),
        ("Susun: t - a - b - u", ["batu", "tabu", "buta"]),
        ("Susun: j - m - e - a", ["meja", "jame", "mjea"]),
        ("Susun: a - m - t - a", ["mata", "tama", "atam"]),
    ]),
    k!("Perkataan berima", "Cari perkataan yang bunyi akhirnya sama.", [
        ("Yang berima dengan 'baju'?", ["laju", "buku", "kaki"]),
        ("Yang berima dengan 'batu'?", ["itu", "meja", "mata"]),
        ("Yang berima dengan 'mata'?", ["kata", "buku", "baju"]),
        ("Yang berima dengan 'buku'?", ["laku", "kaki", "batu"]),
        ("Yang berima dengan 'meja'?", ["raja", "mata", "buku"]),
    ]),
    // D. KOSA KATA DAN TATABAHASA (19-26)
    k!("Kosa kata asas", "Pilih perkataan yang sesuai.", [
        ("Haiwan yang memberi susu?", ["lembu", "ayam", "ikan"]),
        ("Digunakan untuk menulis?", ["pensel", "kasut", "payung"]),
        ("Dipakai di kaki?", ["kasut", "topi", "baju"]),
        ("Tempat murid belajar?", ["sekolah", "hospital", "pasar"]),
        ("Buah berwarna kuning?", ["pisang", "epal", "anggur"]),
    ]),
    k!("Kata nama", "Kata nama ialah nama orang, benda, haiwan atau tempat.", [
        ("Pilih kata nama.", ["kucing", "lari", "manis"]),
        ("Pilih kata nama.", ["meja", "makan", "tinggi"]),
        ("Pilih kata nama.", ["Ali", "tidur", "besar"]),
        ("Pilih kata nama.", ["sekolah", "baca", "laju"]),
        ("Pilih kata nama.", ["ibu", "duduk", "panas"]),
    ]),
    k!("Kata kerja", "Kata kerja ialah perbuatan.", [
        ("Pilih kata kerja.", ["makan", "buku", "merah"]),
        ("Pilih kata kerja.", ["tidur", "kerusi", "kecil"]),
        ("Pilih kata kerja.", ["lari", "topi", "manis"]),
        ("Pilih kata kerja.", ["baca", "pintu", "tinggi"]),
        ("Pilih kata kerja.", ["tulis", "bola", "putih"]),
    ]),
    k!("Kata sifat", "Kata sifat menerangkan keadaan benda.", [
        ("Pilih kata sifat.", ["besar", "makan", "meja"]),
        ("Pilih kata sifat.", ["manis", "tulis", "kucing"]),
        ("Pilih kata sifat.", ["panas", "lari", "buku"]),
        ("Pilih kata sifat.", ["cantik", "baca", "ibu"]),
        ("Pilih kata sifat.", ["tinggi", "tidur", "pen"]),
    ]),
    k!("Lawan kata", "Cari perkataan yang bertentangan makna.", [
        ("Lawan bagi 'besar'?", ["kecil", "tinggi", "panjang"]),
        ("Lawan bagi 'panas'?", ["sejuk", "manis", "lambat"]),
        ("Lawan bagi 'siang'?", ["malam", "pagi", "petang"]),
        ("Lawan bagi 'naik'?", ["turun", "lari", "duduk"]),
        ("Lawan bagi 'baik'?", ["jahat", "cantik", "besar"]),
    ]),
    k!("Kata ganti diri", "Saya, awak, dia, kami, mereka.", [
        ("Pilih kata ganti diri.", ["saya", "meja", "lari"]),
        ("Pilih kata ganti diri.", ["dia", "buku", "besar"]),
        ("Pilih kata ganti diri.", ["kami", "pensel", "manis"]),
        ("Pilih kata ganti diri.", ["awak", "kasut", "tidur"]),
        ("Pilih kata ganti diri.", ["mereka", "pintu", "panas"]),
    ]),
    k!("Kata tunjuk (ini, itu)", "'Ini' untuk yang dekat, 'itu' untuk yang jauh.", [
        ("___ buku saya. (benda dekat)", ["Ini", "Itu", "Apa"]),
        ("___ rumah Ali. (benda jauh)", ["Itu", "Ini", "Siapa"]),
        ("___ bola kita. (benda dekat)", ["Ini", "Itu", "Mana"]),
        ("___ pokok besar. (jauh di sana)", ["Itu", "Ini", "Apa"]),
        ("___ pensel saya. (benda dekat)", ["Ini", "Itu", "Siapa"]),
    ]),
    k!("Kata tanya", "Apa, siapa, di mana, bila, berapa.", [
        ("___ yang sedang makan? (orang)", ["Siapa", "Apa", "Mana"]),
        ("___ kamu makan? (makanan)", ["Apa", "Siapa", "Bila"]),
        ("___ rumah kamu? (tempat)", ["Di mana", "Siapa", "Apa"]),
        ("___ kamu pergi ke sekolah? (masa)", ["Bila", "Siapa", "Apa"]),
        ("___ umur kamu? (bilangan)", ["Berapa", "Siapa", "Mana"]),
    ]),
    // E. AYAT DAN PEMAHAMAN (27-32)
    k!("Lengkapkan ayat", "Pilih perkataan yang sesuai.", [
        ("Ali ___ nasi.", ["makan", "meja", "biru"]),
        ("Saya minum ___.", ["air", "kasut", "buku"]),
        ("Ibu ___ di dapur.", ["memasak", "kasut", "bulat"]),
        ("Adik ___ buku.", ["membaca", "kuning", "pintu"]),
        ("Burung ___ di langit.", ["terbang", "kereta", "biru"]),
    ]),
    k!("Susun perkataan menjadi ayat", "Pilih ayat yang susunannya betul.", [
        ("Pilih ayat yang betul.", ["Ali makan nasi.", "Nasi Ali makan.", "Makan nasi Ali."]),
        ("Pilih ayat yang betul.", ["Ibu masak nasi.", "Masak ibu nasi.", "Nasi masak ibu."]),
        ("Pilih ayat yang betul.", ["Adik baca buku.", "Buku baca adik.", "Baca buku adik."]),
        ("Pilih ayat yang betul.", ["Saya pergi sekolah.", "Pergi saya sekolah.", "Sekolah pergi saya."]),
        ("Pilih ayat yang betul.", ["Kucing minum susu.", "Susu minum kucing.", "Minum kucing susu."]),
    ]),
    k!("Tanda baca (. ? !)", "Titik, soal dan seru.", [
        ("Apa nama kamu_", ["?", ".", "!"]),
        ("Saya suka makan nasi_", [".", "?", "!"]),
        ("Tolong_", ["!", ".", "?"]),
        ("Di mana bola saya_", ["?", ".", "!"]),
        ("Wah, cantiknya bunga itu_", ["!", "?", "."]),
    ]),
    k!("Huruf besar dalam ayat", "Huruf besar di awal ayat dan pada nama khas.", [
        ("Pilih ayat yang betul.", ["Ali pergi ke sekolah.", "ali pergi ke sekolah.", "ali Pergi ke sekolah."]),
        ("Pilih ayat yang betul.", ["Siti suka membaca.", "siti suka membaca.", "Siti Suka membaca."]),
        ("Pilih ayat yang betul.", ["Saya tinggal di Johor.", "Saya tinggal di johor.", "saya tinggal di johor."]),
        ("Pilih ayat yang betul.", ["Hari ini hari Isnin.", "hari ini hari isnin.", "Hari Ini Hari Isnin."]),
        ("Pilih ayat yang betul.", ["Ibu membeli roti.", "ibu membeli roti.", "Ibu Membeli Roti."]),
    ]),
    k!("Memahami ayat", "Baca ayat, kemudian jawab soalan.", [
        ("Ali ada kucing. Kucing itu putih.\nApakah warna kucing Ali?", ["putih", "hitam", "kuning"]),
        ("Ibu ke pasar. Ibu beli ikan.\nIbu beli apa?", ["ikan", "ayam", "sayur"]),
        ("Adik suka bola. Adik main di padang.\nDi mana adik main?", ["padang", "rumah", "sekolah"]),
        ("Aminah rajin. Dia menyapu lantai.\nApa dibuat Aminah?", ["menyapu lantai", "tidur", "menonton"]),
        ("Hari hujan. Ayah bawa payung.\nMengapa ayah bawa payung?", ["hari hujan", "hari panas", "hari malam"]),
    ]),
    k!("Memahami cerita pendek", "Baca cerita, kemudian jawab soalan.", [
        ("Ben bangun awal. Dia mandi, sarapan, lalu ke sekolah.\nApa Ben buat selepas mandi?", ["sarapan", "tidur", "main bola"]),
        ("Sara menanam pokok bunga. Dia menyiram setiap pagi. Bunga itu mekar.\nApa jadi pada bunga itu?", ["mekar", "layu", "hilang"]),
        ("Kancil terjumpa sungai. Ada buaya di dalam sungai. Kancil berfikir cara menyeberang.\nSiapa yang berfikir?", ["Kancil", "Buaya", "Sungai"]),
        ("Pak Din ke kebun. Dia membawa cangkul. Dia menanam sayur.\nApa dibawa Pak Din?", ["cangkul", "payung", "buku"]),
        ("Mira jatuh ketika berlari. Lututnya luka. Ibu menyapu ubat.\nSiapa menyapu ubat?", ["Ibu", "Mira", "Ayah"]),
    ]),
];

// Tajuk kumpulan kemahiran (indeks mula, tajuk)
const KUMPULAN: [(usize, &str); 5] = [
    (0, "A. HURUF DAN BUNYI"),
    (6, "B. SUKU KATA DAN PERKATAAN"),
    (12, "C. BUNYI KHAS DAN EJAAN"),
    (18, "D. KOSA KATA DAN TATABAHASA"),
    (26, "E. AYAT DAN PEMAHAMAN"),
];

// ---------- Input / paparan ----------
fn baca(teks: &str) -> String {
    print!("{}", teks);
    let _ = io::stdout().flush();
    let mut s = String::new();
    if io::stdin().read_line(&mut s).unwrap_or(0) == 0 {
        std::process::exit(0); // input ditutup
    }
    s.trim().to_string()
}

fn pilih(teks: &str, maks: usize) -> usize {
    loop {
        if let Ok(n) = baca(teks).parse::<usize>() {
            if (1..=maks).contains(&n) {
                return n;
            }
        }
        println!("  Taip nombor 1 hingga {} sahaja ya.", maks);
    }
}

fn bintang(n: u8) -> String {
    "★".repeat(n as usize) + &"☆".repeat(3 - n as usize)
}

// ---------- Kemajuan ----------
fn muat() -> Vec<u8> {
    let mut v = vec![0u8; KEMAHIRAN.len()];
    if let Ok(s) = fs::read_to_string(FAIL_KEMAJUAN) {
        for (i, c) in s.trim().chars().take(v.len()).enumerate() {
            v[i] = c.to_digit(10).unwrap_or(0).min(3) as u8;
        }
    }
    v
}

fn simpan(v: &[u8]) {
    let s: String = v.iter().map(|n| char::from(b'0' + n)).collect();
    let _ = fs::write(FAIL_KEMAJUAN, s);
}

// ---------- Permainan ----------
/// Tanya satu soalan. Pulang true jika betul pada percubaan pertama.
fn tanya(s: &Soalan, rng: &mut Rng) -> bool {
    let mut pil: Vec<(&str, bool)> = vec![(s.1[0], true), (s.1[1], false), (s.1[2], false)];
    rng.shuffle(&mut pil);
    println!("\n  {}\n", s.0.replace('\n', "\n  "));
    for (i, (t, _)) in pil.iter().enumerate() {
        println!("    [{}] {}", i + 1, t);
    }
    for cuba in 0..2 {
        let n = pilih("\n  Jawapan (1-3): ", 3);
        if pil[n - 1].1 {
            println!("  ★ Betul! Hebat!");
            return cuba == 0;
        }
        if cuba == 0 {
            println!("  Tidak mengapa. Cuba sekali lagi!");
        }
    }
    let betul = pil.iter().find(|p| p.1).map(|p| p.0).unwrap_or("");
    println!("  Jawapan yang betul: {}. Kita belajar bersama-sama!", betul);
    false
}

fn ganjaran(skor: usize, jumlah: usize) -> u8 {
    let peratus = skor * 100 / jumlah.max(1);
    match peratus {
        100 => 3,
        80..=99 => 2,
        60..=79 => 1,
        _ => 0,
    }
}

fn main_kemahiran(idx: usize, rng: &mut Rng) -> u8 {
    let k = &KEMAHIRAN[idx];
    println!("\n==============================================");
    println!("  Kemahiran {}: {}", idx + 1, k.nama);
    println!("  {}", k.arahan);
    println!("==============================================");
    let mut urutan: Vec<usize> = (0..k.soalan.len()).collect();
    rng.shuffle(&mut urutan);
    let mut skor = 0;
    for (no, &q) in urutan.iter().enumerate() {
        println!("\n  --- Soalan {}/{} ---", no + 1, urutan.len());
        if tanya(&k.soalan[q], rng) {
            skor += 1;
        }
    }
    let b = ganjaran(skor, urutan.len());
    println!("\n  Skor: {}/{}   {}", skor, urutan.len(), bintang(b));
    println!("  {}", match b {
        3 => "Wah, sangat bagus! Kamu juara!",
        2 => "Bagus! Sikit lagi dapat tiga bintang!",
        1 => "Baik! Mari cuba lagi untuk dapat lebih bintang.",
        _ => "Jangan putus asa. Setiap kali cuba, kamu makin pandai!",
    });
    b
}

fn cabaran(rng: &mut Rng) {
    let mut semua: Vec<&Soalan> = KEMAHIRAN.iter().flat_map(|k| k.soalan.iter()).collect();
    rng.shuffle(&mut semua);
    println!("\n==============================================");
    println!("  CABARAN CAMPURAN - 10 soalan rawak!");
    println!("==============================================");
    let mut skor = 0;
    for (no, q) in semua.iter().take(10).enumerate() {
        println!("\n  --- Soalan {}/10 ---", no + 1);
        if tanya(q, rng) {
            skor += 1;
        }
    }
    println!("\n  Skor cabaran: {}/10   {}", skor, bintang(ganjaran(skor, 10)));
}

fn papar_menu(nama: &str, prog: &[u8]) {
    println!("\n##############################################");
    println!("   BELAJAR BAHASA MELAYU  -  Hai, {}!", nama);
    println!("##############################################");
    for (i, k) in KEMAHIRAN.iter().enumerate() {
        if let Some((_, tajuk)) = KUMPULAN.iter().find(|(m, _)| *m == i) {
            println!("\n {}", tajuk);
        }
        println!("  {:>2}. {:<34} {}", i + 1, k.nama, bintang(prog[i]));
    }
    let jumlah: u32 = prog.iter().map(|&n| n as u32).sum();
    println!("\n  Jumlah bintang: {}/{}", jumlah, prog.len() * 3);
    println!("  [1-{}] pilih kemahiran   [C] cabaran campuran   [K] keluar", KEMAHIRAN.len());
}

fn main() {
    let mut rng = Rng::new();
    let mut nama = baca("Siapa nama kamu? ");
    if nama.is_empty() {
        nama = "Kawan".to_string();
    }
    let mut prog = muat();
    loop {
        papar_menu(&nama, &prog);
        let p = baca("\n  Pilihan: ").to_lowercase();
        match p.as_str() {
            "k" => {
                println!("\n  Terima kasih bermain, {}! Jumpa lagi!", nama);
                break;
            }
            "c" => cabaran(&mut rng),
            _ => match p.parse::<usize>() {
                Ok(n) if (1..=KEMAHIRAN.len()).contains(&n) => {
                    let b = main_kemahiran(n - 1, &mut rng);
                    if b > prog[n - 1] {
                        prog[n - 1] = b;
                        simpan(&prog);
                    }
                }
                _ => println!("  Pilihan tidak betul. Cuba lagi."),
            },
        }
        baca("\n  Tekan Enter untuk sambung...");
    }
}
