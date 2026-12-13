# Verifikasi Skema Database Sprint 03

## 1. Tujuan

Melakukan pemeriksaan struktur database SQLite `server/game.db` untuk memastikan migrasi, tabel, PRIMARY KEY, UNIQUE constraint, dan data tersimpan sesuai skema.

## 2. Hasil Pemeriksaan

Database ditemukan pada `server/game.db` dengan ukuran 45.056 bytes.

Lima tabel berhasil ditemukan:

- battle_logs
- player_catches
- player_saves
- schema_migrations
- users

## 3. Catatan Migrasi

Dua migrasi tercatat pada tabel `schema_migrations`:

- 01_init.sql
- 03_weather_and_battle.sql

## 4. Verifikasi Constraint

### Tabel battle_logs

Memiliki PRIMARY KEY pada kolom `id` dan UNIQUE constraint gabungan pada:

- user_id
- battle_id
- turn_no

Constraint tersebut mencegah penyimpanan catatan giliran pertarungan yang sama secara berulang.

### Tabel player_catches

Menggunakan composite PRIMARY KEY pada:

- user_id (urutan 1)
- catch_id (urutan 2)

### Tabel users

Memiliki PRIMARY KEY pada `id` dan UNIQUE constraint pada `username`.

### Tabel lainnya

- player_saves: PRIMARY KEY pada user_id.
- schema_migrations: PRIMARY KEY pada name.

## 5. Jumlah Data

| Tabel             | Jumlah |
| ----------------- | -----: |
| battle_logs       |      4 |
| player_catches    |      1 |
| player_saves      |      1 |
| schema_migrations |      2 |
| users             |      1 |

## 6. Kesimpulan

Pemeriksaan struktur database berhasil dilakukan menggunakan Python dan SQLite3. Seluruh tabel berhasil ditemukan, catatan migrasi teridentifikasi, serta penggunaan PRIMARY KEY dan UNIQUE constraint berhasil diverifikasi.

Hasil ini membuktikan struktur dan constraint database sesuai dengan hasil pemeriksaan. Pengujian persistensi aplikasi setelah restart merupakan pengujian terpisah.



<!-- PS C:\Users\ASUS TUF\Mochi-Cat-Delivery> @'
>> import sqlite3
>> 
>> db = sqlite3.connect("server/game.db")
>> cursor = db.cursor()
>> 
>> print("=== DAFTAR TABEL DATABASE ===")
>> cursor.execute("""
>>     SELECT name FROM sqlite_master
>>     WHERE type = 'table'
>>     ORDER BY name
>> """)
>> 
>> tables = cursor.fetchall()
>> 
>> for (table,) in tables:
>>     print(f"\n=== TABEL: {table} ===")
>> 
>>     cursor.execute(f'PRAGMA table_info("{table}")')
>>     for column in cursor.fetchall():
>>         print(column)
>> 
>>     cursor.execute(f'PRAGMA index_list("{table}")')
>>     print("Index:", cursor.fetchall())
>> 
>> print("\n=== JUMLAH DATA ===")
>> for (table,) in tables:
>>     cursor.execute(f'SELECT COUNT(*) FROM "{table}"')
>>     print(f"{table}: {cursor.fetchone()[0]} baris")
>> 
>> db.close()
>> '@ | python -
=== DAFTAR TABEL DATABASE ===

=== TABEL: battle_logs ===
(0, 'id', 'INTEGER', 0, None, 1)
(1, 'user_id', 'INTEGER', 1, None, 0)
(2, 'battle_id', 'TEXT', 1, None, 0)
(3, 'turn_no', 'INTEGER', 1, None, 0)
(4, 'encounter', 'INTEGER', 1, None, 0)
(5, 'action', 'TEXT', 1, None, 0)
(6, 'enemy_action', 'TEXT', 1, None, 0)
(7, 'player_hp', 'INTEGER', 1, None, 0)
(8, 'enemy_hp', 'INTEGER', 1, None, 0)
(9, 'outcome', 'TEXT', 1, None, 0)
Index: [(0, 'battle_logs_user_order', 0, 'c', 0), (1, 'sqlite_autoindex_battle_logs_1', 1, 'u', 0)]

=== TABEL: player_catches ===
(0, 'user_id', 'INTEGER', 1, None, 1)
(1, 'catch_id', 'INTEGER', 1, None, 2)
Index: [(0, 'sqlite_autoindex_player_catches_1', 1, 'pk', 0)]

=== TABEL: player_saves ===
(0, 'user_id', 'INTEGER', 0, None, 1)
(1, 'updated_at', 'DATETIME', 1, 'CURRENT_TIMESTAMP', 0)
(2, 'current_weather', 'INTEGER', 1, '0', 0)
Index: []

=== TABEL: schema_migrations ===
(0, 'name', 'TEXT', 0, None, 1)
(1, 'applied_at', 'DATETIME', 1, 'CURRENT_TIMESTAMP', 0)
Index: [(0, 'sqlite_autoindex_schema_migrations_1', 1, 'pk', 0)]

=== TABEL: users ===
(0, 'id', 'INTEGER', 0, None, 1)
(1, 'username', 'TEXT', 1, None, 0)
(2, 'password_hash', 'TEXT', 1, None, 0)
Index: [(0, 'sqlite_autoindex_users_1', 1, 'u', 0)]

=== JUMLAH DATA ===
battle_logs: 4 baris
player_catches: 1 baris
player_saves: 1 baris
schema_migrations: 2 baris
users: 1 baris
PS C:\Users\ASUS TUF\Mochi-Cat-Delivery> @'
>> import sqlite3
>> 
>> db = sqlite3.connect("server/game.db")
>> cursor = db.cursor()
>> 
>> print("=== CATATAN MIGRASI ===")
>> cursor.execute("SELECT name, applied_at FROM schema_migrations ORDER BY name")
>> for row in cursor.fetchall():
>>     print(row)
>> 
>> print("\n=== DEFINISI TABEL battle_logs ===")
>> cursor.execute("""
>>     SELECT sql FROM sqlite_master
>>     WHERE type = 'table' AND name = 'battle_logs'
>> """)
>> print(cursor.fetchone()[0])
>> 
>> print("\n=== DETAIL INDEKS UNIK battle_logs ===")
>> cursor.execute("PRAGMA index_list('battle_logs')")
>> for index in cursor.fetchall():
>>     print("Indeks:", index[1], "| Unique:", index[2])
>>     cursor.execute(f'PRAGMA index_info("{index[1]}")')
>>     print("Kolom:", [row[2] for row in cursor.fetchall()])
>> 
>> print("\n=== DETAIL PRIMARY KEY player_catches ===")
>> cursor.execute("PRAGMA table_info('player_catches')")
>> for row in cursor.fetchall():
>>     if row[5] > 0:
>>         print("Kolom:", row[1], "| Urutan PK:", row[5])
>> 
>> db.close()
>> '@ | python -
=== CATATAN MIGRASI ===
('01_init.sql', '2026-12-13 17:26:50')
('03_weather_and_battle.sql', '2026-12-13 17:26:50')

=== DEFINISI TABEL battle_logs ===
CREATE TABLE battle_logs (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES player_saves(user_id) ON DELETE CASCADE,
    battle_id TEXT NOT NULL CHECK (length(battle_id) > 0),
    turn_no INTEGER NOT NULL CHECK (turn_no > 0),
    encounter INTEGER NOT NULL CHECK (encounter BETWEEN 0 AND 3),
    action TEXT NOT NULL CHECK (length(action) > 0),
    enemy_action TEXT NOT NULL CHECK (length(enemy_action) > 0),
    player_hp INTEGER NOT NULL CHECK (player_hp >= 0),
    enemy_hp INTEGER NOT NULL CHECK (enemy_hp >= 0),
    outcome TEXT NOT NULL CHECK (length(outcome) > 0),
    UNIQUE (user_id, battle_id, turn_no)
)

=== DETAIL INDEKS UNIK battle_logs ===
Indeks: battle_logs_user_order | Unique: 0
Kolom: ['user_id', 'id']
Indeks: sqlite_autoindex_battle_logs_1 | Unique: 1
Kolom: ['user_id', 'battle_id', 'turn_no']

=== DETAIL PRIMARY KEY player_catches ===
Kolom: user_id | Urutan PK: 1
Kolom: catch_id | Urutan PK: 2
PS C:\Users\ASUS TUF\Mochi-Cat-Delivery>  -->