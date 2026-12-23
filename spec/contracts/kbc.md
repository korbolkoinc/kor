# KBC İkili Kapsayıcı Sözleşmesi

> Kaynak: `docs/rfcs/0014-kir-rvsdg-egraph-kbc-libkir.md` §3 (normatif alan adları) ve
> `spec/diagnostics/error-registry.toml` (`K0100`, `K0101`). Tüm çok baytlı alanlar
> küçük-endian'dır.

## 1 · Kapsayıcı

### KBC-CONTAINER-001 · `KBC3` kapsayıcısı
`.kbc` dosyası `KBC3` kapsayıcısıdır: 64 B başlık + bölüm tablosu + bölüm yükleri. Geçersiz
sihir, desteklenmeyen ABI sürümü veya bozuk bölüm tablosu `K0100` (`KbcMalformedHeader`)
üretir. Dosya BLAKE3 bütünlük özetiyle doğrulanır; uyuşmazlık veya `CAP_MANIFEST` tavan
aşımı `K0101` (`KbcChecksumOrCapMismatch`) üretir.

### KBC-SECTION-008 · Bölüm tablosu
Her bölüm kaydı `(id: u32, flags: u32, offset: u64, length: u64)` taşır. Bölümler
sıralıdır, çakışmaz, hizalıdır ve dosya sonunu aşmaz. Bilinmeyen bölüm kimliği yok sayılır
(ileri uyumluluk); bilinmeyen bayrak reddedilir.

## 2 · Başlık

### KBC-HEADER-002 · 64 B `KbcHeader`
| Ofset | Boyut | Alan |
| --- | --- | --- |
| `0x00` | 4 | Sihir (`KBC` + sürüm baytı) |
| `0x04` | 2 | `abi_major: u16` |
| `0x06` | 2 | `abi_minor: u16` |
| `0x08` | 4 | `contract_flags: u32` |
| `0x0C` | 4 | `section_count: u32` |
| `0x10` | 4 | `section_table_off: u32` |
| `0x14` | 4 | `exec_model_mask: u32` |
| `0x18` | 8 | Ayrılmış; **MUST** sıfır |
| `0x20` | 32 | `content_blake3: [u8; 32]` |
| `0x40` | … | Bölüm yükleri |

### KBC-DIGEST-003 · `content_blake3` kapsamı
`content_blake3 = BLAKE3(bytes[0x00..0x20] || bytes[0x40..EOF])`:

- İlk 32 bayt (`0x00..0x20`) özete girer.
- Özet alanının kendisi (`0x20..0x40`) girmez.
- Yük tamamı (`0x40..EOF`) girer.

Başlıkta herhangi bir alan değişir ve özet güncellenmezse `K0101` üretilir.

### KBC-FLAGS-004 · `contract_flags` ve `exec_model_mask`
`contract_flags` her biri bir sözleşme eksenini temsil eden doğrulanmış bit kümesidir:
`runtime`, `trap`, `alloc` ve `forbids` eksenleri ayrı bitlerdir; bilinmeyen bit
reddedilir. `exec_model_mask` hangi yürütme modellerinin (JIT, AOT, wasm32, GPU) bu
modülde kullanılabileceğini belirtir. İki alan birbiriyle tutarlı olmalıdır; çelişki
`K0100` üretir.

## 3 · `.kri` Arayüz Hash'leri

### KBC-KRI-005 · Altı ayrık hash
Tek düz `.kri` özeti yasaktır. Her hash ayrı 32 B BLAKE3 alanıdır:

| Hash | Kapsam |
| --- | --- |
| `api_sig_hash` | Kamusal API imza yüzeyi; erken kesme anahtarı |
| `pal_iface_hash` | PAL hedef modüllerinin export imza eşitliği (`sys.pal_windows`/`sys.pal_linux`/`sys.pal_wasm` ↔ kanonik `sys.pal`) |
| `cap_manifest_hash` | Yetenek/efekt sözleşmesi ve `CAP_MANIFEST` semver kimliği |
| `ffi_abi_hash` | Harici C/extern ABI imza kilidi |
| `mono_cache_key` | `abiClass`-anahtarlı monomorfizasyon önbellek anahtarı |
| `collect_index_hash` | `collectFunctions<@Attr>` indeks yalıtımı; `api_sig_hash` içine girmez |

Gövde, yerel değişken veya `private` yardımcı değişikliği `api_sig_hash`'i değiştirmez;
bağımlı modüller 0 ms'de atlanır. Kamusal yetenek kümesinin genişlemesi kırıcı (major),
daralması uyumludur.

## 4 · Kanıt ve Ret Tabloları

### KBC-PROOF-006 · `PROOF_CERTS` dürüst kapsamı
`PROOF_CERTS` bölümü yalnız açıkça beyan edilmiş yükümlülükler için makine ile denetlenebilir
sertifikalar taşır:

- Sertifika yokluğu "kanıt yok" demektir; hiçbir zaman "kanıtlandı" sayılmaz.
- Doğrulama O(N)'dir; arama, ispat üretme veya çözücü çağrısı yapmaz.
- `@verify` `unknown` sonucu fail-closed'dur: yeniden yazma kapalı, uyarı açık.
- Sertifika içeriği `content_blake3` kapsamındadır; sonradan eklenen sertifika kapsayıcıyı
  yeniden mühürler.

### KBC-REJECT-007 · `OP_REJECTS` tablosu
`OP_REJECTS` her modül için `(L, op, R, mesaj)` kayıtlarını tutar; kaynak
`@reject("...")` bildirimleridir. Bu tablo sembol/ABI tablosunun parçası **değildir**:
reddedilen operatör çağrılamaz, `fn` işaretçisi alamaz, `.kri` API özetine girmez.
Çözümleme `(L, op, R)` için iki modülün tablosuna bakar; eşleşme varsa özel mesajla durur.
