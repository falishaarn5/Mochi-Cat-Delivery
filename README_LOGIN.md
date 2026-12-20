# README LOGIN – VECTOR VALLEY SPRINT 04

## 1. Deskripsi

Vector Valley Sprint 04 menggunakan sistem autentikasi untuk mengidentifikasi pemain dan menyimpan progres permainan. Sistem login dikembangkan menggunakan backend Rust dengan framework Axum serta database SQLite untuk menyimpan informasi akun dan progres pemain.

Pemain harus melakukan login sebelum dapat mengakses fitur permainan dan panel basement.

## 2. Alur Login

Alur login pada aplikasi Vector Valley Sprint 04 adalah sebagai berikut:

1. Pemain membuka aplikasi melalui browser pada alamat `http://localhost:43106/`.
2. Sistem menampilkan halaman login yang meminta pemain memasukkan username dan password.
3. Aplikasi mengirimkan data login ke endpoint `/api/login`.
4. Server memeriksa username pada database SQLite.
5. Jika username belum terdaftar, sistem membuat akun baru dan menyimpan password dalam bentuk hash menggunakan algoritma Argon2.
6. Jika username sudah terdaftar, server memverifikasi password yang dimasukkan dengan hash password yang tersimpan.
7. Jika autentikasi berhasil, server membuat sesi login dan mengirimkan cookie sesi kepada browser.
8. Pemain dapat mengakses permainan setelah berhasil login.
9. Sistem menggunakan sesi login untuk mengidentifikasi pemain ketika mengakses fitur permainan dan progres.
10. Jika username atau password tidak sesuai, server menolak autentikasi dan pemain harus mencoba login kembali.

## 3. Cara Menjalankan Program

### A. Persiapan

Pastikan perangkat sudah memiliki:
- Rust dan Cargo.
- Target WebAssembly.
- wasm-pack.
- Perangkat build C/C++ sesuai platform.

Buka terminal pada folder utama proyek, kemudian jalankan:

```bash
rustup target add wasm32-unknown-unknown
```

### B. Menjalankan Pengujian dan Build WASM

Masuk ke folder `game_wasm`:

```bash
cd game_wasm
cargo test --locked
```

Setelah itu, lakukan build WebAssembly:

```bash
wasm-pack build --target web --out-dir ../public/pkg
```

### C. Menjalankan Server

Kembali ke folder utama proyek, lalu masuk ke folder `server`:

```bash
cd ../server
cargo run --locked
```

Jika server berhasil dijalankan, aplikasi dapat diakses melalui browser:

**http://localhost:43106/**

Secara default, server menggunakan port `43106`. Port dapat diubah melalui environment variable `VECTOR_VALLEY_PORT`.

Biarkan terminal server tetap berjalan selama aplikasi digunakan.

## 4. Akun Uji Coba

Sistem login mendukung pembuatan akun secara otomatis ketika pemain memasukkan username yang belum terdaftar.

Contoh kredensial untuk pengujian:

| Keterangan | Data |
|---|---|
| Username | `uji-sprint04` |
| Password | `Vector-Uji-04!` |
| Database | `server/game.db` |
| Port server | `43106` |

**Catatan:**
- Kredensial di atas merupakan contoh akun uji coba yang dapat digunakan untuk registrasi pertama.
- Gunakan username yang belum pernah terdaftar.
- Pada login pertama, sistem akan membuat akun secara otomatis.
- Pada login berikutnya, gunakan username dan password yang sama.
- Jika username sudah terdaftar tetapi password salah, sistem akan menolak login.

## 5. Penyimpanan Data dan Keamanan Sesi

Aplikasi menggunakan SQLite untuk menyimpan informasi akun dan progres pemain pada file `server/game.db`.

Mekanisme keamanan yang diterapkan meliputi:

1. Password disimpan dalam bentuk hash menggunakan algoritma Argon2, bukan sebagai teks biasa.
2. Sesi login dikelola oleh server dan diidentifikasi melalui cookie.
3. Cookie sesi menggunakan atribut `HttpOnly` dan `SameSite=Strict`.
4. Masa berlaku sesi login adalah 8 jam.
5. Data progres pemain disimpan dalam database sehingga dapat dimuat kembali setelah pemain login menggunakan akun yang sama.
6. Sesi login disimpan di memori server, sehingga pemain perlu melakukan login kembali setelah server dimulai ulang.

## 6. Kesimpulan

Sistem login Vector Valley Sprint 04 memungkinkan pemain melakukan registrasi otomatis dan autentikasi menggunakan username serta password. Dengan integrasi Axum, Argon2, dan SQLite, sistem dapat mengelola autentikasi sekaligus menyimpan data akun dan progres permainan. Penggunaan sesi berbasis cookie membantu server mengidentifikasi pemain ketika mengakses fitur permainan.