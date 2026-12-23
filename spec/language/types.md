# Tip Sistemi

> Kaynak: `spec/grammar/kor.ungrammar` (`StructDecl`, `ClassDecl`, `EnumDecl`, `UnionDecl`,
> `InterfaceDecl`, `TypeRef`), `spec/diagnostics/error-registry.toml`. Bu belge yüzeyin
> normatif anlamını tanımlar.

## 1 · İlkel Tipler ve Birimler

### TYP-PRIM-001 · İlkel tip kümesi
`bool`, `char`, `i8`..`i128`, `u8`..`u128`, `isize`, `usize`, `f32`, `f64`, `void`, `never`
ilkel tiplerdir. Sayısal genişlik ve işaretlilik dönüşümleri açıktır (bkz. `LEX-CONV-008`).

### TYP-UNIT-002 · Boyutsal birimler
`unit` ve `affine unit` tanımları çalışma zamanında **0 bayt** kaplar (`q = 0`). Farklı
boyutların toplanması `E0220` (`IncompatibleUnitDimensions`), iki afin noktanın toplanması
`E0225` (`InvalidAffineUnitOp`) ile reddedilir. Birim değerleri çalışma zamanına kaçamaz;
yalnız derleme zamanında sabitlenip yükseltilebilir.

## 2 · Bileşik Tipler

### TYP-STRUCT-003 · `struct` saf değerdir
`struct` bir **değer** tipidir: `q = ω`, örtük kopyalanabilir (POD). `struct` içinde `class`
veya `linear` alan **MUST NOT** bulunur (`E0305`, `ClassFieldInValueStruct`); `struct`
`destroy` bildiremez (`E0325`, `DestroyOnValueStruct`). Kalıtım yoktur; davranış paylaşımı
`forward`, `extend` ve bileşim ile yapılır.

### TYP-CLASS-004 · `class` kimliktir
`class` bir **kimlik** tipidir: `q = 1`, yalnız taşınabilir (move-only), örtük kopya yasaktır
(`E0302`, `ImplicitCopyOfMoveOnly`), otomatik RAII `destroy` taşır. Varsayılan olarak
`final`'dır. `class` yerleşimi stack/heap ayrımı değil, çokluk semantiğidir.

### TYP-CLASS-LINEAR-005 · `linear class`
`linear class` katı doğrusaldır: açık `move func` ile her yolda tam bir kez tüketilmelidir
(`E0303`, `UnconsumedLinearResource`; dallarda asimetrik tüketim `E0304`,
`AsymmetricLinearBranch`). `destroy` bildiremez.

### TYP-CLASS-PINNED-006 · `pinned class`
`pinned class` adres-sabittir: kurulduktan sonra taşınamaz veya takas edilemez. Yerinde
kurulur ve yerinde yıkılır. `InitSlice<T>` bu sınıfın standart örneğidir (bkz. `REG-ALLOC-004`).

### TYP-ENUM-007 · `enum` tek kanonik ADT
`enum` tek kanonik cebirsel veri tipidir; ayrı bir "sealed struct" biçimi yoktur. Varyantlar
`Variant(payload...)`, `Variant { alanlar }` veya `.Variant` yolu ile yazılır. Desen eşlemede
`switch` eksiksiz olmak zorundadır (`E0410`).

### TYP-ENUM-COMMON-008 · `enum common`
`enum common { ... }` tüm varyantların paylaştığı alanları tanımlar; ortak alanlar her
varyantta aynı ofset ve tipte bulunur. Ortak alan dışında varyanta özgü alan tanımlamak
`E0201` (`TypeMismatch`) üretir.

### TYP-UNION-009 · `union` yalnız `Trivial`
`union` yalnız `Trivial` üyeleri barındırır ve `@layout(.c)` ile C uyumlu yerleşime sahiptir.
Aktif üye takibi dili tarafından yapılmaz; `union` okuması `raw` bağlamda veya aktif üyeyi
kanıtlayan `@layout(.c)` görünümü üzerinden yapılır. `class`/`linear` üye `E0208`
(`CapabilityMismatch`) ile reddedilir.

### TYP-DISTINCT-010 · `distinct struct`
`distinct struct Name(Base)` yeni bir nominal tip üretir; taban tipin metotlarını örtük
devralmaz. Dönüşüm açık `as`/`from` ile yapılır. Amaç birim güvenliği ve yanlış tip
karışmasını engellemektir.

### TYP-FINITE-011 · `Finite<T>`
`Finite<T>` (`T` kayan nokta) NaN ve sonsuzu dışlar; kanonik eşitlikte `-0.0 == +0.0`'dır.
`+`, `-`, `*` sonucu sonlu değilse deterministik trap atar; `/?` bölme taşarsa `null`
döndürür. `Finite<T>` `Pod` değildir ve `@fp(.reassoc)` kapsamına girmez.

### TYP-DECIMAL-012 · `std.decimal.Dec128`
Ondalık 128-bit tip dil çekirdeğinde değil, `std.decimal` modülünde `Dec128` olarak yaşar;
`dec"..."` etiketli şablonu IEEE 754-2019 `decimal128` değerini üretir. Yuvarlama kipi
gerektiren bölme için `Dec128<meta R: RoundingMode>` veya açık `a.div(b, .HalfEven)` kullanılır;
düz `Dec128` üzerinde `/` reddedilir (`TYP-REJECT-020`).

## 3 · Arayüz Paylaşımı: `forward`, `extend`, `sealed`

### TYP-FORWARD-013 · `forward` kilitli beş kural
`alan: T forward I1, I2` alanın arayüz üyelerini dış tipe delege eder. Beş kural kilitlidir:

1. Açık arayüz listesi **MUST** vardır (`E0285`, `ForwardWithoutInterface`).
2. İletme tamdır: kısmi elle ezme veya çakışan üye yasaktır (`E0284`,
   `ForwardPartialOverride`).
3. Çıplak `Self` döndüren metot **MUST NOT** iletilir (`E0286`, `ForwardSelfMethod`).
4. `move this` alıcılı metot **MUST NOT** iletilir (`E0287`, `ForwardMoveThis`).
5. `sealed interface` yalnız tanımlandığı modül içinde iletilir
   (`E0281`, `SealedInterfaceViolation`).

İletilen metot içeride yalnız alanın tipini `this` olarak görür; dış tipin diğer alanlarına
erişemez.

### TYP-EXTEND-014 · `extend` ve uyum (coherence)
`extend HedefTip { ... }` tip tanımı dışında metot ekler. `extend`, hedefin paketinde veya
arayüzün paketinde tanımlanmalıdır; aksi `E0288` (`OrphanExtendViolation`). `extend` ile
eklenen üyeler `.kri` arayüz hash'ine girer ve yetenek semver'i açısından kırıcı sayılır.

### TYP-SEALED-015 · `sealed interface`
`sealed interface` yalnız tanımlandığı modülde uygulanabilir; dış modülde uyum veya
genişletme `E0281` (`SealedInterfaceViolation`) üretir. Mühürlü arayüz, `dyn` tavanı için
kapalı bir uygulama kümesi garanti eder.

## 4 · Yetki Dilimleri ve Dinamik Kutular

### TYP-SLICE-016 · `T.{m}` yetki dilimleri
Parametre konumunda `Store.{read, write}` yazımı varsayılan olarak **statik monomorph**'tur
(0 vtable, 0 thunk). Kurallar:

- Arayüz gövdesinde boşluk her yerde `pure` + hatasızdır: `in func len(): usize` kesin
  `pure`'dır. Somut tipe bırakılan hata ve efekt yalnız `! _ uses _` ile beyan edilir; `?`
  yalnız `Option<T>`'ye aittir.
- Tek metotlu dilimde `s` kısaltması `s.m` demektir.
- En az yetki (POLA): dilimde olmayan üyeyi çağırmak derleme hatasıdır; teşhis adı
  `CapabilitySliceViolation`'dır ve sayısal kodu registry'de henüz ayrılmamıştır.
- `s: Store.{read}` çağrılmadan `struct` içine taşınıyorsa dilim değil, jenerik
  `<S: Store>(move s: S)` kullanılır.

### TYP-DYN-017 · `dyn T.{...}` kanonik `.rodata` yuvaları
Dinamik dağıtım yalnız açık `dyn` yazıldığında kullanılır: `dyn Store.{read}`.

- Bir arayüz için `.rodata` içinde **tek kanonik vtable düzeni** üretilir; yuva indeksi
  bildirim sırasından gelir. `dyn Store.{read, write}` → `dyn Store.{read}` daraltması
  **0 komuttur** (aynı fat pointer, yalnız tip görünümü daralır).
- Arayüze yalnız **sona eklenen non-generic** metotlar yeni yuva alır; eski yuvalar asla
  kaydırılmaz.
- Object-safety yalnız seçilen dilimdeki metotlar için denetlenir (`E0289`,
  `InterfaceNotObjectSafe`); jenerik metot vtable yuvası almaz.
- `inout s: dyn Store.{read}` yeniden bağlanamaz; yeniden bağlama yalnız sahipli
  `Own<dyn Store.{read}>` üzerinde serbesttir.

## 5 · Saf Cebirsel Operatörler

### TYP-OPERATOR-018 · Operatör imzası
Saf operatörler `pure func (in a: L) op (in b: R): Out` biçimindedir:

- Tüm ikili/tekli operatör operandları **MUST** `in` (salt-okunur ödünç) olur; asla `move`.
- Yalnız bileşik atamanın sol tarafı (`+=`, `-=`, `*=`, `/=`, `+|=`, `+%=`) `inout` alır.
- Operatörler %100 `pure`'dır: 0 heap, 0 I/O, 0 örtük dönüşüm.
- `(L, op, R)` çözümlemesi yalnız `L` ve `R`'nin tanımlandığı en fazla iki modülün `.kri`
  operatör tablosunda aranır; tek geçişli ve $O(1)$'dir.

### TYP-OPERATOR-SYM-019 · `@symmetric` ve `@commutative`
- `@symmetric` yalnız heterojen `L != R` operandlarda geçerlidir ve argümanları çeviren ön
  yüz şekeridir; E-Graph'a dokunmaz. İzinli operatörler: `+`, `+%`, `+|`, `+?`, `*`, `*%`,
  `*|`, `*?`, `&`, `|`, `^`, `==`; `-` veya `/` üzerinde `@symmetric` derleme hatasıdır.
  `(foreign, local)` yalnız `local`'in modülünde tanımlanır (`E0288`).
- `@commutative` yalnız homojen `L == R` operandlarda geçerlidir ve SMT ile kanıtlanır;
  `unknown` sonucu fail-closed olarak yeniden yazmayı kapatır.

### TYP-REJECT-020 · `@reject("...")`
`@reject` normal bir fonksiyon imzası **değildir**: `: never` dönüş tipi yoktur, sembol/ABI
tablosuna girmez, çağrılamaz, `fn` işaretçisi alınamaz. `.kri` içinde yalnız ayrı
`OP_REJECTS` teşhis tablosunda `(L, op, R, mesaj)` olarak yaşar; çözümleme eşleşirse özel
mesajla durur. `+?` tanımlandığında `+` otomatik `(a +? b) ?? trap()` olarak türetilir;
`+%` ve `+|` asla türetilmez.

## 6 · Jenerik Sınırlar

### TYP-GENERIC-021 · Sınır ve arite denetimi
Jenerik argüman sayısı bildirimle eşleşmelidir (`E0252`, `GenericArityMismatch`); sınırı
sağlamayan parametre `E0250` (`UnsatisfiedGenericBound`); uyum bildirilen arayüzün zorunlu
metodu eksikse `E0251` (`InterfaceMethodMissing`). `meta const` jenerik argümanlar
derleme zamanında değerlendirilir (`E0260`, `E0261`).

### TYP-LENS-022 · `::` lens operatörü
`::` **yalnızca** lens operatörüdür (`User::name`, `Scene::camera::fov`, `obj.(lens)`);
modül yolu daima `.` ile ayrılır. Lens birinci sınıf değerdir ve `meta` bağlamında
çözülür. `private` alana dışarıdan lens uygulamak yasaktır; yalnız tanımlayan modül
erişebilir.
