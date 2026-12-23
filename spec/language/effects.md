# Efektler, Hatalar ve Alemler

> Kaynak: `spec/grammar/kor.ungrammar` (`EffectClause`, `ErrorUnion`, `ConstraintExpr`),
> `spec/diagnostics/error-registry.toml` (`E0270`–`E0277`, `E0573`, `E0606`). Kanonik
> efekt bitleri ve `realm` tanımları `spec/registry/effects.toml` içindedir.

## 1 · `pure` ve `uses`

### EFF-PURE-001 · Saflık tanımı
`pure func` hiçbir gözlemlenebilir yan etki taşımaz: `uses {}`. `pure` **totallik değildir**;
trap-sizlik veya sonlanma taahhüdü vermez. Optimizatör bir `pure` çağrıyı dal dışına yalnız
`@verify(.noTrap)` kanıtı varsa taşıyabilir. `pure func` ile `<E: effects>` aynı imzada
**MUST NOT** bulunur.

### EFF-USES-002 · Kapalı efekt kümesi
`uses { ... }` bir üst sınırdır: gövdenin ve çağrı grafiğinin ürettiği her efekt bu kümenin
elemanı olmak zorundadır. Tek elemanlı kümede bile parantez zorunludur: `uses { Fs.Read }`.
Aile adı (`Fs`, `Net`, `Io`, `Alloc`) yapraklarının birleşimi anlamına gelir. Açık `uses {}`
yalnız `pure` ile ifade edilir; boş `uses {}` yazımı `E0275` (`EmptyUsesForbidden`) üretir.
Bilinmeyen veya özellik uzayıyla çakışan ad `E0276` (`InvalidEffectOrProperty`) üretir.

## 2 · Hata Birleşimleri

### EFF-ERROR-003 · `! E1 | E2` cebirsel hata birleşimi
Hata türü yalnız `|` ile birleşir: `! ParseErr | CancelErr`. Katman-1 hataları sıfır
`.eh_frame` ile değer olarak döner; `try` veya `catch` olmadan yutulamaz (`E0420`,
`UnhandledErrorCall`). Hata yokluğu `void` değil `never`'dır: `Err: error = never`.
Hata kümeleri üzerinde `+` **MUST NOT** kullanılır; efektler `uses`, hatalar `|` ile yazılır.

## 3 · Özellikler ve `forbids`

### EFF-PROP-004 · Dört efekt özelliği
Her efekt biti dört özellikten bir veya birkaçını taşır:

| Özellik | Anlam |
| --- | --- |
| `Blocking` | İş parçacığını bloke edebilir |
| `Unbounded` | Sınırsız kaynak/bellek tüketebilir |
| `Nondeterministic` | Gözlemlenebilir sonuç ortama bağlıdır |
| `Observability` | Dışarıya gözlemlenebilir kayıt bırakır |

`forbids { ... }` hem özellik adı (`Blocking`, `Unbounded`, `Nondeterministic`,
`Observability`) hem somut efekt adı (`Foreign`, `Fs.Write`, `Diag`) kabul eder.

### EFF-FORBID-005 · Geçişli yasak
`forbids` beyanı çağrı grafiği boyunca geçişlidir. İhlal `E0274`
(`EffectPropertyForbidden`) ve en kısa çok-adımlı nedensellik zinciri ile raporlanır.
`forbids { ... }` fonksiyon üzerinde `{efekt | özellik}` kabul eder; `Err: error` tür
sınırında ise `{hata tipi}` kabul eder:
`export func retry<T, Err: error forbids { CancelErr }>(op: fn(): T ! Err): T ! Err`.
Ayrı bir `excludes` anahtar kelimesi yoktur.

## 4 · Çıkarım ve Tavanlar

### EFF-INFER-006 · Sabit-nokta çıkarımı
Paket içindeki tüm fonksiyonlarda (karşılıklı özyineleme dâhil) çağrı grafiği üzerinde
aşağıdan-yukarıya sabit-nokta efekt çıkarımı yürür; her kenar `(caller, callSpan, callee)`
olarak saklanır. Çıkarım SCC bazındadır: karşılıklı özyineleme döngüleri tek güçlü bağlı
bileşen olarak yakınsar.

### EFF-CEILING-007 · İki katmanlı tavan
- **Statik tavan** (`kor.ws` `ceilings` ve `.kri` `CAP_MANIFEST`): efekt/özellik etiketleri.
- **Çalışma zamanı daraltması**: yalnız `with` handler değerleri (klasör tutamacı, arena,
  bellek sınırı).

`export` bir fonksiyonun çıkarılan efektleri kendi `uses` beyanını, modül tavanını veya
kilitli `.kri` arayüzünü aşarsa `E0573` (`PublicEffectExpansion`) verilir. `.kri` kilidi
monotoniktir: küme daralması uyumlu, genişlemesi kırıcıdır. Bildirilmemiş bir çağrı efekti
`E0270` (`UnhandledEffect`), tavan aşımı `E0272` (`EffectCeilingBreach`) üretir.

### EFF-WITH-008 · `with` aile kapatması
`with h = e { ... }` handler'ı yalnız daraltılmış tek efekti değil, bağlı olduğu tüm efekt
ailesini (`family(h)`) kapatır. Gövdede handler tipinde olmayan bir aile üyesinin
kullanılması `E0277` (`WithFamilyCapabilityDenied`) üretir. `with` bir ifadedir
(`WithExpr`), deyim bloğu değildir ve blok tail ifadesiyle değer üretir.

## 5 · Fail-Closed Alemler (`realm`)

### EFF-REALM-009 · Allow-list kafesi
`realm` yalnız efekt bitmask'ı üzerinde tanımlı bir allow-list kafesidir: yazılmayan tüm
mevcut ve gelecekteki efektler otomatik yasaktır (fail-closed). Standart alemler:

| Alem | İzin |
| --- | --- |
| `HardPure` | `{}` — `Reclaim` dâhil hiçbir şey |
| `Pure` | `{ Reclaim }` |
| `Realtime` | `{ Alloc.Frame, Atomic }` |
| `LockBody` | `{ Alloc.Frame, Atomic, Reclaim }` |
| `LockBodyPure` | `{ Alloc.Frame, Atomic }` |
| `Lockstep` | `{ Alloc.Frame, Alloc.Heap, Reclaim }` |
| `Unsuspended` | `* & ~{ Suspend, Spawn }` |

`allow *` bilinçli fail-open kısaltmadır ve izolasyon alemlerinde (`HardPure`, `Pure`,
`Realtime`, `LockBody`, `LockBodyPure`, `Lockstep`) kullanılamaz. Küme cebiri tek bitwise
işleme iner: `AudioDsp = Realtime & ~Atomic`, `SimNet = Lockstep | { Net.Sim }`.
`realm` konumu modül başında, fonksiyon başında, `while held` üzerinde veya `dyn` tavanında
doğrudan yazılır; `in` anahtar kelimesi bu amaçla aşırı yüklenmez.

## 6 · Alem-Daraltan Kiralamalar

### EFF-HOLD-010 · `hold` / `release` semantiği
`hold x = try kaynak.acquire()` tek-atışlık `yield` çağrısını bağlar; `x` yaşadığı sürece
etkin alem `HeldRealm(x)` ile kesişir:

`EffectiveRealm(p) = BaseRealm ∩ ⋂ HeldRealm(h)`

Kurallar:

1. **Tek doğrudan kaynak:** sağ taraf tek bir `yield` çağrısıdır (isteğe bağlı `try` ile);
   `hold x = if cond { a.lock() } else { b.lock() }` geçersizdir (`HoldConditionalOrigin`).
2. **Katı LIFO:** `hold a; hold b; release a` derleme hatasıdır (`HoldEscapeViolation`
   ailesi).
3. **Uniform-join CFG:** birleşen tüm dallarda `ActiveHolds` kümesi özdeş olmalıdır; tek
   kolda bırakıp birleşmek `HoldAsymmetricRelease` üretir.
4. `hold` edilen değer `return` edilemez, `struct`'a saklanamaz, kapsam dışına çıkamaz.

Bu üç kiralama ihlali için ayrılmış teşhis adları `HoldEscapeViolation`,
`HoldAsymmetricRelease` ve `HoldConditionalOrigin`'dir; sayısal kodları
`spec/diagnostics/error-registry.toml` içinde henüz tahsis edilmemiştir.

### EFF-HOLD-ESCAPE-011 · `release` anında kaçış ve yakalama denetimi
`release x` çağrı noktasında:

- `x`'e bağlı (`ρ_alloc`) canlı ve `destroy` gerektiren (non-`Trivial`) bir yerel değişken
  hâlâ kapsamdaysa, veya
- bekleyen bir `defer`/`errdefer` `x`'i ya da `x`'ten türeyen bir ödüncü yakalıyorsa

`release x` **MUST NOT** kullanılır (`E0365`, `RegionEscapeViolation`). Kullanıcı
non-`Trivial` değeri önce iç `{ ... }` bloğunda bitirir: sıfır UAF, sıfır FD sızıntısı,
sıfır gizli erken-drop.

## 7 · Gizlilik ve İptal

### EFF-SECRET-012 · `Secret<T>` fail-closed ve dürüst sabit-zaman sınırı
`Secret<T>` afin bir `class`'tır (`q = 1`, move-only); varsayılan `destroy` belleği
`mem.zero_volatile` ile sıfırlar, `Debug`/format çıktısında içerik gizlenir ve değer
`forbids { Observability, Foreign }` bağlamında dışarıya sızmaz. **Dürüst sınır:**
`Secret<T>` sabit-zaman kanıtı **değildir**; yalnız hatalı yolun açıkça yasaklanmasını ve
sıfırlamayı sağlar. Gerçek sabit-zaman iddiası yalnız `@verify` 2-güvenlik kanıtı ile
(RFC-0012) desteklenebilir.

### EFF-CANCEL-013 · `CancelErr` yutma yasağı
`CancelErr` iptal sinyalidir ve wildcard ile yutulamaz: `catch (_)` veya `switch _` kolu
`E0606` (`CancelErrWildcardForbidden`) üretir. C3 uyumlu desen: çıplak tanımlayıcı
bağlamadır; iptal kolu `CancelErr.Cancelled`, `.Cancelled` veya `c: CancelErr` ile yazılır.
