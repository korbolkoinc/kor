# KIR Ara Dili Sözleşmesi

> Kaynak: `crates/kor-kir/src/{ir,types,layout}.rs` ve
> `spec/diagnostics/error-registry.toml` (`K0100`–`K0135`). `.kir` insan-okunur metin,
> `.kbc` ikili kapsayıcıdır (bkz. `spec/contracts/kbc.md`).

## 1 · RVSDG Düğümleri

### KIR-REGION-001 · `omega` bölge kökü
Her bölge `omega` düğümüyle başlar: bölge parametreleri ve sonuçları taşır. Temel blok,
`goto`, `phi`, `undef` ve `poison` **yoktur**; her değer tek bir üretici düğüme sahiptir.
Yapısal düğümler `omega`, `gamma`, `theta`, `lambda`, `delta`, `rec` kümesidir.

### KIR-GAMMA-002 · `gamma` koşullu bölge
`gamma` bir yüklem üzerinde N yollu dallanmadır; her dal bir bölge olup sonuçlarını
`gamma` sonucuna verir. Tüm dallar aynı sonuç aritesini ve uyumlu tipleri üretmek
zorundadır; uyumsuzluk `K0110` (`KirPortTypeMismatch`) üretir. Dal sırası deterministiktir
ve kaynak sırasından gelir.

### KIR-THETA-003 · `theta` ön-kontrol `gamma`
`theta` döngüsü, ön-kontrollü bir `gamma` ile modellenir: giriş bölgesi koşulu üretir,
`gamma` `(devam, çıkış-değeri)` çiftini döndürür; `devam` dalı döngü gövdesini yeniden
`theta` parametrelerine besler. Döngü değişkenleri `theta` parametreleriyle taşınır; ayrı
`phi` düğümü yoktur.

### KIR-LAMBDA-004 · `lambda` ve yakalama
`lambda` bir fonksiyon değeridir: yakalanan değerler bölge parametreleri olarak açıkça
listelenir, gizli yakalama yoktur. `rec` özyinelemeli fonksiyon grubunu, `delta` ise
çoğaltılmış gövde örneklerini temsil eder.

## 2 · Durum Jetonları

### KIR-STATE-005 · Doğrusal durum zinciri
Yan etkiler doğrusal durum jetonlarıyla taşınır: `!m` bellek, `!a` atomik, `!t` iş parçacığı,
`!f` fiber, `!e` hata. Her düğüm jetonu tam bir kez tüketir ve yenisini üretir; `K0120`
(`KirLinearEdgeViolation`) çift tüketim veya tüketilmemiş jetonu reddeder. Jeton sırası
program sırasıdır; optimizasyon bu sırayı bozamaz.

### KIR-LOCK-011 · Tekil `!l: state.lock`
Kilit durumu tek bir `!l: state.lock` jetonuyla taşınır. Kilit tutan bölge
`forbids { Lock, Suspend }` taşır: iç içe kilit ve askı yasaktır. Jeton `hold`/`release`
çiftiyle aynı LIFO yığında açılır ve kapanır.

## 3 · Yetenek Maskesi ve Tipler

### KIR-CAP-006 · 96-bit `KirCapMask`
Her `lambda` 96-bit `KirCapMask` taşır (3 × 32 bit). Maske, `.kri` `CAP_MANIFEST` özetiyle
birebir aynı bit düzenini kullanır: düşük 32 bit pozitif `uses`, orta 32 bit `forbids`,
yüksek 32 bit özellik talepleri. Maske genişlemesi kırıcı, daralması uyumludur.

### KIR-TYPE-007 · `KirType` etiketleri
`KirType` etiket uzayı KBC ile paylaşılır: `I128 = 25`, `U128 = 26`, `InteriorMut = 27`.
`I128`/`U128` 16 B boyut ve 16 B hizalama taşır. `InteriorMut` tam bir salt-okunur
işaretçiyi sarar (`InteriorMut<ptr.ro<T>>`) ve aynı-yuva kuralıyla yazma yetkisi verir
(bkz. `MEM-INTERIOR-006`).

## 4 · Doğrulayıcı

### KIR-VERIFY-008 · Tek geçişli O(N) doğrulama
`verify_module` tek geçişte doğrular:

| Kod | Ad | Kural |
| --- | --- | --- |
| `K0100` | `KbcMalformedHeader` | Geçersiz sihir, desteklenmeyen ABI sürümü, bozuk bölüm tablosu |
| `K0101` | `KbcChecksumOrCapMismatch` | BLAKE3 bütünlük özeti veya `CAP_MANIFEST` tavanı uyuşmaz |
| `K0110` | `KirPortTypeMismatch` | Düğüm operand/sonuç tipi uyuşmazlığı, dengesiz `gamma` dalı |
| `K0120` | `KirLinearEdgeViolation` | Doğrusal değer veya durum jetonu tam bir kez tüketilmedi |
| `K0135` | `KirGpuProfileViolation` | `.gpu` bağlamında özyineleme (`Rec`) veya izinsiz host işlemi |

Doğrulayıcı hata sonrası durmaz: bilinen düğümü atlar, bölge sınırında senkronize olur.

## 5 · Optimizasyon Sözleşmeleri

### KIR-OPT-009 · BCE ve LICM sözleşmeleri
Dallanma koşulu eleme (BCE) ve döngü değişmezi taşıma (LICM):

- `gamma` dalı kaldırılabilir yalnız koşul sabit ve dal sonuçları aynı tip ise.
- LICM bir düğümü `theta` gövdesinden çıkarabilir yalnız düğüm efekt taşımıyorsa ve tüm
  `theta` yinelemelerinde aynı değeri üretiyorsa.
- Durum jetonu tüketen hiçbir düğüm bölge dışına taşınamaz; sıra korunur.

## 6 · Atomik ve İç Mutasyon Değişmezleri

### KIR-ATOMIC-010 · `Atomic` / `InteriorMut` durum zinciri
Her atomik işlem `!a` jetonunu tam bir kez tüketir ve üretir; aynı işlem iki kez aynı jetonu kullanamaz. `InteriorMut<ptr.ro<T>>` değeri `!m` jetonuyla eşleştirilir: yazma yalnız aynı pointee için ve jeton sırayla tüketilerek yapılır. Jeton çoğaltma veya `gamma` dallarında dengesiz tüketim `K0120` üretir.
