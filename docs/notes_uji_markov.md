# Catatan Verifikasi Uji Unit Rantai Markov (`game_wasm`)

# 1. Perintah Pengujian
Pengujian dijalankan di dalam folder `game_wasm/` dengan perintah:
`cargo test --locked`

# 2. Hasil Uji Unit (`8 passed; 0 failed`)
Seluruh skenario pengujian pada modul `markov` telah lulus (`ok`):
1. `advances_reference_distribution`: Mengecek hitungan peluang langkah pertama ($x(1)$) sudah sesuai dengan rumus manual.
2. `handles_absorbing_periodic_and_identity_chains`: Mengecek bahwa kode tetap aman saat menghadapi kondisi peluang yang berhenti di satu titik, berulang-ulang, maupun tidak berubah.
3. `reference_stationary_distribution_is_a_fixed_point`: Mengecek bahwa hasil distribusi akhir ($\pi$) sudah stabil dan tidak berubah lagi saat dikalikan ulang ($P\pi \approx \pi$).
4. `sampling_uses_the_distribution_and_threads_the_seed`: Mengecek bahwa pemilihan aksi (Serang/Bertahan) sudah sesuai dengan persentase peluangnya.

# 3. Kesimpulan
Semua kode perhitungan di `markov.rs` sudah berjalan benar tanpa *error* dan siap lanjut ke tahap *build* WebAssembly.