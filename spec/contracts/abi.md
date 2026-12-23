# ABI Sözleşmeleri

> Kaynak: `spec/grammar/kor.ungrammar` (`StructDecl`, `ClassDecl`, `InterfaceDecl`,
> `ExternFuncDecl`), `spec/diagnostics/error-registry.toml` (`E0511`, `E0512`, `E0570`,
> `E0572`). Yerleşim değerleri hedefe göre derleyici `kir.layout` sorgusundan gelir.

## 1 · Yerleşim

### ABI-LAYOUT-001 · Düzen niteleyicileri
Varsayılan `@layout(.optimal)`'dir. Açık niteleyiciler:

| Niteleyici | Anlam |
| --- | --- |
| `@layout(.c)` | C99 uyumlu yerleşim; `.kabi` için zorunlu |
| `@layout(.packed)` | Hizasız paketleme; hizasız `inout` ödüncü reddedilir |
| `@layout(.bitfield(...))` | Bit alanı düzeni; `raw` erişim gerektirir |

`@cacheAligned` önbellek satırı hizası verir. `struct` alanları bildirim sırasıyla
kurulur ve yıkılır.

### ABI-SCALAR-002 · Skaler yerleşimler
`bool` 1/1, `i8`/`u8` 1/1, `i16`/`u16` 2/2, `i32`/`u32` 4/4, `i64`/`u64` 8/8,
`isize`/`usize` 8/8, `f32` 4/4, `f64` 8/8 (boyut/hizalama, bayt). İşaretçi 8 B,
dilim ve `str` 16 B (`ptr` + `len`), `String` 24 B (16 B SSO dâhil).

### ABI-WIDE-003 · 128-bit kuralı
`i128`/`u128` **16 B boyut / 16 B hizalama** taşır. `.kabi` sınırında 128-bit değer
doğrudan yazmaçta değil, `out_param`/`in` işaretçisi üzerinden geçirilir; C tarafında
`__int128` veya eşdeğer iki sözcüklü yapı olarak temsil edilir.

## 2 · Dinamik Kutular

### ABI-DYN-004 · `dyn T.{...}` kanonik yuva tablosu
`dyn T.{m}` iki sözcüklü fat pointer'dır: veri işaretçisi + `.rodata` vtable işaretçisi.
Vtable, arayüz başına **tek kanonik** tablodur:

- Yuva indeksi = metot bildirim sırası; asla yeniden sıralanmaz.
- Arayüze yalnız **sona eklenen non-generic** metotlar yeni yuva alır (tail-only kuralı).
- Dilim daraltması yalnız görünümü değiştirir; aynı fat pointer 0 komutla kullanılır.
- Jenerik metotlar vtable yuvası almaz; object-safety yalnız seçilen dilim için denetlenir.

### ABI-THIN-005 · `@thin` tek işaretçi vtable
`@thin` / `thin<Base>` tek işaretçidir (8 B): ofset-0 vptr, yalnız `class` üzerinde
kullanılır. `dyn` ile karıştırılmaz: `thin` kalıtım tabanlı tek işaretçi düzeni, `dyn` ise
dilim tabanlı çift sözcük düzenidir.

## 3 · `.kabi` Köprü Kuralları

### ABI-KABI-SLICE-006 · `checked_slice`
C tarafından gelen `(ptr, len)` çifti `T[]`'ye dönüştürülmeden önce doğrulanır:
`len > i32.MAX` reddedilir (taşma koruması); `ptr == null && len == 0` boş dilim kabul
edilir; `ptr == null && len != 0` reddedilir. Doğrulama başarısızsa `null` döner, dilim
üretilmez.

### ABI-KABI-OUT-007 · `out_param`
C çıkış işaretçisi KOR tarafında `T?` olarak modellenir: `null` "değer yok" demektir.
Çıkış yalnız işlem başarılıysa yazılır; hata yolunda çağıranın yuvasına dokunulmaz. Örnek:
`Statement?` döndüren hazırlık çağrısı; başarısızlıkta `null`, kısmi yazım yok.

### ABI-KABI-WITH-008 · `withStmt`
C kaynağı (ör. hazırlanmış statement) `withStmt` geri çağırma bölgesine `ρ_cb` ile bağlanır: tutamaç yalnız blok boyunca yaşar, bloğun dışına taşınamaz veya `struct` alanına saklanamaz (bkz. `REG-CB-ESCAPE-003`). Blok normal veya hata çıkışında aynı LIFO sırada serbest bırakılır.

### ABI-KABI-ATTR-012 · `@kabi` hedefi
`@kabi` / `@kabi(name: "...")` yalnız `export` öğelerde geçerlidir; `private`/`internal`,
somutlaşmamış jenerik, packed/bitfield, kapanış veya geçersiz argüman reddedilir. Tüm
boyut/hizalama/ofset değerleri gerçek `kir.layout` çıktısından alınır ve 64-bit
deterministik `abiHash` üretilir.

## 4. C-ABI Danışma Yüzeyi

### ABI-EXTERN-011 · `raw extern "C"` sınırı
`raw extern "C"` parametre ve dönüş tipleri C-ABI uyumlu olmalıdır: ilkel skalerler veya
ham işaretçiler; uyumsuz tip `E0511` (`InvalidExternSignature`) üretir. `ro*` üzerine yazma
`E0512` (`InvalidPointerOp`). Çıplak `extern "C"` ve `raw { ... }` varsayılan olarak
maksimal efekt kümesini taşır; insan denetimli daraltma yalnız
`raw @trust_effects(Fs.Read, ...) extern "C" ...` biçimindedir. `str` C tarafında
`struct KorStr { const uint8_t* ptr; size_t len; }` (16 B) olarak geçer; `struct`
parametreleri işaretçiyle, `struct` dönüşleri `out_result` ile taşınır. Düşebilir
fonksiyonlar `int32_t` durum kodu + `T* out_result` + `int32_t* out_error` düzeni kullanır.

## 5 · Workspace ve Paket Sözleşmesi

### ABI-WS-009 · `kor.ws` kanonik grameri
`kor.ws` yalnız şu biçimi taşır:

```kor
workspace "kor1" {
    targets {
        windows   = "sys.pal_windows"
        linux     = "sys.pal_linux"
        wasm32    = "sys.pal_wasm"
        portable  = "sys.pal"
        canonical = "sys.pal"
    }
    layer core {
        modules  = ["core.intrinsics"]
        allow    = []
        ceilings = ["-Io", "-Fs"]
    }
    layer std {
        modules = ["std.list", "std.str"]
        allow   = ["core", "sys"]
    }
}
```

`targets` PAL eşlemesini tutar (`canonical` açık yedektir). İzin verilmeyen katman
ithalatı `E0570` (`ArchitecturalLayerViolation`), tavan aşımı `E0572`
(`SupplyChainCapabilityBreach`), eksik modül `E0560` (`ModuleNotFound`), döngüsel modül
ithalatı `E0562` (`CyclicModuleImport`) üretir. `runtime`, `trap`, `alloc`, `forbids` gibi
sözleşme alanları `kor.ws`'e **MUST NOT** konur.

### ABI-PKG-010 · `kor.pkg` sözleşme alanları
Paket sözleşmesi yalnız `kor.pkg` içinde yaşar:

```toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2026"
entry = "src/main.kr"

runtime = "hosted"        # "hosted" | "none"
trap    = "abort"         # "abort" | "hook"  (runtime = "none" iken zorunlu)
alloc   = "injected"      # "none" | "injected" | "heap"
forbids = ["Fs.*", "Net.*", "Env", "Foreign"]
```

`runtime`, `trap`, `alloc` ve `forbids` bağımsız sözleşme eksenleridir; tek bir profil
etiketi altında birleştirilmez. Bağımlılık `ceilings` listeleri tedarik zinciri tavanına
girer ve aşım `E0572` üretir.
