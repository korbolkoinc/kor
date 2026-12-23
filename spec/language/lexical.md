# Sözcüksel Yapı

> Kaynak: `spec/grammar/kor.ungrammar` (CST biçimi), `spec/diagnostics/error-registry.toml`
> (teşhis kodları). Bu belge `kor.ungrammar` içindeki `Literal`, `IdentRef` ve trivia
> sözleşmesini yorumlar.

## 1 · Kaynak Kodlama

### LEX-UTF8-001 · UTF-8 kaynak
Her `.kr` kaynak dosyası geçerli UTF-8 olmak **MUST**'dır. Geçersiz bayt dizisi `E0001`
(`InvalidUtf8Source`) ile reddedilir.

### LEX-BIDI-002 · Trojan Source kalkanı
Çıplak çift yönlü kontrol karakterleri (U+202A–U+202E, U+2066–U+2069, U+200E, U+200F, U+061C)
kaynakta ve yorumlarda **MUST NOT** bulunur; `E0003` (`ForbiddenBidiControlChar`). Yalnızca
`\u{...}` kaçışıyla yazılabilir.

### LEX-IDENT-005 · Tanımlayıcılar
Tanımlayıcılar Unicode 16.0 `XID_Start`/`XID_Continue` kümesini izler; görsel olarak
karıştırılabilir yazı sistemlerini karıştıran tanımlayıcı `E0004` (`ConfusableIdentifier`)
ile reddedilir. `_` tek başına bir tanımlayıcı değildir.

## 2 · Trivia ve Yorumlar

### LEX-TRIVIA-003 · Kayıpsız CST
Trivia (`whitespace`, `line_comment`, `doc_comment`, `block_comment`) Red-Green CST içinde
token'lar arasında **MUST** korunur; `root.to_string() == source` değişmezı geçerli ve bozuk
girdi için de tutarlıdır. Trivia için yan kanal yoktur.

### LEX-COMMENT-004 · Yorum biçimleri
- `//` satır yorumu.
- `///` doküman yorumu (semantik belge kaynağı).
- `/* ... */` blok yorumu; iç içe geçebilir. Kapanmayan blok yorumu `E0102`
  (`UnclosedDelimiter`) üretir.

## 3 · Sayısal Değişmezler

### LEX-NUM-006 · Sayı tabanları
Ondalık, `0x` onaltılık, `0b` ikili ve `0o` sekizli tamsayı değişmezleri; `f32`/`f64` için
ondalık kesir ve üs kabul edilir. Hedef tipin sınırını aşan değişmez `E0020`
(`LiteralOutOfRange`) ile reddedilir.

### LEX-NUM-SEP-007 · `_` ayırıcı
Rakam grupları tek `_` ile ayrılabilir (`1_000_000`, `0xFF_EC`, `0b1010_0101`, `1.5e-3`).
`_` iki rakam arasında **MUST** yer alır: baştaki, sondaki veya ardışık `_` `E0002`
(`InvalidToken`) üretir.

### LEX-CONV-008 · Örtük sayısal dönüşüm yasağı
Farklı genişlik veya işaretlilikteki tamsayılar arasında örtük dönüşüm **MUST NOT** yapılır
(`E0202`, `ImplicitNumericConversion`). Açık dönüşüm `as`, `.from`, `.truncTo<T>()`,
`.satTo<T>()`, `.tryTo<T>()` ile yazılır. Kaydırma miktarı `ShiftBits<T>` aralığında
kanıtlanmalıdır (`E0205`, `UncheckedShiftAmount`).

## 4 · Aritmetik Operatörler

### LEX-ARITH-009 · Dört kipli tamsayı aritmetiği
Aritmetik kipi operatörün yazımıyla seçilir; modal bir nitelik yoktur. Tüm kipler tüm
profillerde aynı davranır:

| Kip | Operatörler | Taşma / sıfıra bölme |
| --- | --- | --- |
| Kesin (varsayılan) | `+`, `-`, `*`, `/`, `%` | Deterministik trap |
| Modüler | `+%`, `-%`, `*%` | İkiye tümleyen sarmalama |
| Doygun | `+\|`, `-\|`, `*\|` | `[MIN, MAX]` aralığına kilitleme |
| Kontrollü | `+?`, `-?`, `*?`, `/?` | `T?` döner; taşmada `null` |

Kontrollü aritmetik `T?` döndürür; niche'i olmayan tiplerde `T?` bellekte ek bayrak taşır.
Aralık kanıtıyla `T?` → `T` daraltması bir optimizasyon **SHOULD**'dur, tip kuralı değildir.
`@fp(.reassoc)` `Finite<T>` işlemlerini kapsamaz.

## 5 · Metin Ailesi

### LEX-TEXT-010 · Beş üyeli metin ailesi
Metin tek bir aile ile temsil edilir:

| Tip | Bellek | Sahiplik / kodlama |
| --- | --- | --- |
| `str` | 16 B (`ptr`, `len`) | Salt-okunur UTF-8 dilimi, `q = ω` |
| `String` | 24 B (16 B SSO) | Sahipli `class` (`q = 1`), RAII `destroy` |
| `FixedString<meta Cap>` | Yığın içi | Sabit kapasiteli, heap'siz UTF-8 |
| `OsStr` / `Path` | Platform metni | İşletim sistemi yolu/argümanı; UTF-8 garantisi yoktur |
| `CStr` | Ödünç | C ABI sınırında NUL ile sonlanmış bayt görünümü |

`str` ve `String` UTF-8 taşır; `OsStr`/`Path` platform kodlaması taşır ve doğrudan `str`'ye
dönüştürülmesi `tryTo` gerektirir. `CStr` yalnız `raw`/FFI sınırında oluşturulur.
`FixedString` tanımda `FixedString<meta Cap>`, kullanımda `FixedString<128>` yazılır.
Kanonik bayt görünümü `s.bytes` (parantezsiz `u8[]` özelliği) biçimindedir.

### LEX-TEXT-EQ-011 · Değer eşitliği
`str == str`, `String == String`, `String == str` ve `str == String` ham UTF-8 bayt bazında
değer eşitliğidir: sıfır kopya, sıfır gizli Unicode normalizasyonu.

### LEX-TEXT-ORDER-012 · Sıralama yasağı
`str` ve `String` üzerinde `<`, `<=`, `>`, `>=` **MUST NOT** kullanılır (`E0201`,
`TypeMismatch`). Bayt sırası için `.cmpBytes(...)`, dil sırası için açık karşılaştırıcı
kullanılır.

## 6 · Enterpolasyon ve Etiketli Şablonlar

### LEX-INTERP-013 · Tek enterpolasyon ayrıştırıcısı
`$"..."` ve `$$"..."` aynı ayrıştırıcıyı kullanır: `"` öncesindeki `$` sayısı `K`, delik
sayısını belirler; `K` adet `$` `K` adet `{{ ... }}` deliği açar. `K = 1` iken `{{` ve `}}`
kaçış dizisidir.

- `$"..."` statik tipi bir `IStringSink` bekleyen konumda sıfır tahsislidir (`uses {}`);
  `String` konumunda örtük `StringBuilder` üretir (`uses { Alloc.Heap }`).
- Sink konumunda ara `String` tahsisi yapılmaz; skaler delikler yığın `FixedWriter`
  üzerinden yazılır. `forbids { Unbounded }` altında String üretimi `E0274`; eksik `Alloc`
  tavanı `E0272` verir.

### LEX-TEMPLATE-014 · Etiketli şablonlar
`view"""..."""`, `dec"..."` ve `json"""..."""` gibi önekli dizgeler tek bir etiketli şablon
ilkelini kullanır: önek, üreten `meta literal` işlevini seçer. Önek ile açılış tırnağı
**MUST** bitişik olur; arada boşluk sözdizimi hatasıdır. Etiketli şablonlar `macro literal`
ailesinin tek genişleme noktasıdır; ayrı bir "5 makro türü" yoktur.

## 7 · Pre-Main Disiplini

### LEX-PREMAIN-015 · Statik ilkleyici yasağı
`main` öncesi çalışan gizli statik kurucu **MUST NOT** üretilir (`E0040`,
`RuntimeGlobalInitializerForbidden`). Modül düzeyindeki `const` ve `meta const` ifadeleri
derleme zamanında sabit olmak zorundadır.
