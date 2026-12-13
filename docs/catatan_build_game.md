# Dokumentasi Alur Build WASM & Hasil Uji Duel Trainer (Sprint 03)

# 1. Alur Kompilasi WebAssembly & Server Lokal
1. Kompilasi modul Rust `game_wasm` menjadi paket WebAssembly dari dalam folder `game_wasm/`:
   `wasm-pack build --target web --out-dir ../public/pkg`
2. Menjalankan server lokal pada port `43104` dari dalam folder `server/`:
   `cargo run --locked`
3. Membuka aplikasi di peramban melalui `http://localhost:43104` dan masuk menggunakan akun uji.

# 2. Hasil Pengamatan Duel Trainer (Giliran Pertama)
* **Slime Aktif:** Slime Bara (42 HP awal -> 36 HP setelah giliran 1)
* **Matriks Transisi Lawan (P):**
  * Dari **Serang**: ke Serang `80%`, ke Bertahan `20%`
  * Dari **Bertahan**: ke Serang `30%`, ke Bertahan `70%`
* **Distribusi Peluang Giliran 1 (x(1) = P × x(0)):**
  * **Peluang Serang:** `80%`
  * **Peluang Bertahan:** `20%`
* **Hasil Eksekusi Giliran 1:** Pemain memilih aksi **Serang**, dan aksi lawan yang terpilih (*sampling*) adalah **Serang** (HP lawan berkurang dari `35` menjadi `27` HP).
* **Kesimpulan Pengujian:** Antarmuka duel terbuka normal saat menekan tombol `E` di dekat Trainer dan menampilkan distribusi peluang langkah pertama yang sesuai dengan hasil perkalian matriks Rantai Markov.