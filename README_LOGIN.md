@'
# README LOGIN - VECTOR VALLEY SPRINT 04

## Identitas Kelompok
- Alfina Azizah Anggrhaeni (251524034)
- Alia Ardani (251524035)
- Nazwa Rizqika Azzahra (251524060)

## Alur Login
1. Pengguna membuka halaman game melalui browser.
2. Pengguna memasukkan username dan password.
3. Login pertama dengan username baru akan membuat akun lokal.
4. Setelah berhasil login, pengguna dapat memasuki Laboratorium Matriks melalui tangga di samping menara.
5. Progres penyelesaian panel disimpan dalam database SQLite lokal.
6. Login ulang menggunakan akun yang sama akan memuat progres sebelumnya.

## Persiapan
- Rust dan Cargo
- Perangkat build C/C++
- wasm-pack
- Target wasm32-unknown-unknown

## Cara Menjalankan Program
Jalankan perintah berikut dari folder utama proyek:

rustup target add wasm32-unknown-unknown
cd game_wasm
cargo test --locked
wasm-pack build --target web --out-dir ../public/pkg
cd ../server
cargo run --locked

Buka browser melalui alamat:
http://localhost:43106/

## Akun Uji Coba
Username: KoncoAdudu
Password: PremanPolban

Akun tersebut digunakan khusus untuk pengujian lokal.
Jika database belum tersedia, akun dibuat saat login pertama.
Tidak diperlukan akun eksternal.

## Konfigurasi Login
- Server: localhost
- Port: 43106
- Database: server/game.db
- Database dibuat secara otomatis oleh program.

## Pengujian Persistensi
1. Selesaikan seluruh panel B1 sampai B4.
2. Pastikan progres menunjukkan 4/4 panel.
3. Hentikan server menggunakan Ctrl+C.
4. Jalankan kembali server menggunakan cargo run --locked.
5. Login menggunakan akun yang sama.
6. Pastikan progres tetap 4/4 panel.
'@ | Set-Content -Encoding UTF8 README_LOGIN.md