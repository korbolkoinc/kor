# Bellek Modeli

> Kaynak: `spec/grammar/kor.ungrammar` (`TypeSuffix`, `PtrSuffix`, `SliceSuffix`,
> `PostfixDerefExpr`), `spec/diagnostics/error-registry.toml` (`E0310`, `E0320`, `E0510`–
> `E0512`). İşaretçi cebiri postfix'tir ve soldan sağa okunur.

## 1 · İşaretçi ve Dilim Biçimleri

### MEM-FORMS-001 · Beş işaretçi biçimi
| Tip | Anlam |
| --- | --- |
| `T*` | 8 B ham işaretçi, yazılabilir, non-null |
| `T[*]` | 8 B ham işaretçi, çok elemanlı, non-null |
| `T ro*` | 8 B salt-okunur ham işaretçi, non-null |
| `T ro[*]` | 8 B salt-okunur çok elemanlı işaretçi, non-null |
| `T*?` / `T[*]?` | Null alabilen varyantlar |

`T*` ve `T ro*` non-null'dır; null gerekliyse `T*?` zorunludur. `T[]` 16 B (ptr + len)
sınır-kontrollü dilimdir; varsayılan salt-okunurdur, yazılabilirlik `inout` parametre kipiyle
gelir. İşaretçi tamsayıdan örtük üretilmez.

### MEM-DEREF-002 · Zorunlu `p.*` ve alan erişimi
Dereferans daima `p.*` ile açıkça yazılır; `p.*.field` alan erişimi için zorunludur. Örtük
dereferans yoktur. Postfix `.*` zinciri soldan sağa uygulanır.

## 2 · İşaretçi Üzerinden Yazma

### MEM-WRITE-003 · `Trivial` kapılı atama ve RAII ilkelleri
`p.* = v` yalnız `T: Trivial` iken serbesttir (bit kopyası). `Trivial` olmayan `T` için
açık ilkeller kullanılır:

| İlkel | Sözleşme |
| --- | --- |
| `writeInit<T>(p: T*, move value: T)` | Başlatılmamış yuvaya kurar; eski değer yoktur |
| `readMove<T>(p: T*): T` | Yuvayı taşıyarak boşaltır; sonrası başlatılmamıştır |
| `dropInPlace<T>(p: T*)` | Yerinde yıkar; yuva başlatılmamış kalır |

Bu üç işlem çift-tüketimi ve çift-yıkımı engeller: `readMove` sonrası `dropInPlace` çağrısı
`E0301`, `writeInit` öncesi okuma `E0303` üretir.

## 3 · `ro` ve Dönüşüm

### MEM-RO-004 · `ro` koruyan `cast`
`as` dönüşümü `ro` niteleyicisini **korur**: `T ro*` → `T*` dönüşümü yalnız `raw` bağlamda
açık `castMut` ile yapılır. `ro*` üzerine yazma `E0512` (`InvalidPointerOp`) üretir. `raw`
işlemler `raw { ... }` bloğu veya `raw func` gerektirir (`E0510`, `RawOperationRequiresRawContext`).
`raw extern "C"` parametre ve dönüş tipleri C-ABI uyumlu olmalıdır (`E0511`,
`InvalidExternSignature`).

## 4 · Kesin Köken (Strict Provenance)

### MEM-PROVENANCE-005 · `addr` / `withAddr` / `fromAddr`
İşaretçi ↔ tamsayı örtük dönüşümü yasaktır. Açık yüzey:

- `p.addr(): usize` gözlenebilir adres verir.
- `p.withAddr(a: usize): T*?` aynı kökeni koruyarak adresi değiştirir; kanıtlanamıyorsa `null`.
- `T.fromAddr(a: usize): T*?` yalnız `raw` bağlamda açık köken iddiasıyla yeni işaretçi üretir.

Köken bilgisi işaretçiyle birlikte taşınır; tamsayıya yalnız `addr` ile çıkılır.

## 5 · İç Mutasyon

### MEM-INTERIOR-006 · `InteriorMut<ptr.ro<T>> -> ptr<T>` aynı-yuva kuralı
`InteriorMut<ptr.ro<T>>` tek bir salt-okunur işaretçiyi sarar ve aynı gösterilen yuvaya
yazılabilir erişim sağlar. Dönüşüm yalnız aynı pointee için geçerlidir; farklı bir yuvaya
yönlendirme yasaktır. Bu tip `@interior_mut` sayılır: `in` alıcısı E-Graph/CSE tarafından
değişmez okuma olarak değerlendirilemez.

## 6 · Ayırıcı Sözleşmesi

### MEM-ALLOC-007 · `IAllocator` ham arayüz
`reallocate` ve `deallocate` daima `raw in` alır ve `u8[*]` (veya lineer `AllocBlock`) ile
çalışır; asla `u8*` almaz:

```kor
raw in func reallocate(ptr: u8[*], oldLayout: MemLayout, newLayout: MemLayout): AllocBlock ! AllocErr
raw in func deallocate(ptr: u8[*], layout: MemLayout): void uses { Reclaim }
```

`pure func` doğrudan `raw { alloc.deallocate(...) }` çağıramaz (`E0274`); yalnız kendi yerel
sahip değerlerinin otomatik `destroy`'u içindeki `Reclaim`'e izin verilir. Gerçek-zamanlı/ISR
kodu `forbids { Reclaim }` yazarak yerel yıkımı dahi reddedebilir. `ArenaAlloc.deallocate`
no-op'tur (`uses {}`; `{} ⊆ { Reclaim }` kovaryansıyla uyar).

### MEM-SLICE-008 · Dilim sınırları
`T[]` dilimi `ptr` + `len` taşır ve her indeks erişimi sınır denetimlidir; sabit boyutlu
`T[N]` dizisinde sabit indeks derleme zamanında denetlenir (`E0210`,
`ArrayIndexOutOfBounds`). Dizim olmayan değeri indekslemek `E0212` (`NotIndexable`), dizi
değişmezi uzunluk uyuşmazlığı `E0211` (`ArrayLengthMismatch`) üretir. Yerel dilim kaçışı
`E0320` (`EscapingLocalSlice`), bölge kaçışı `E0365`'tir.
