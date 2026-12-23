# Sahiplik ve Nicelik

> Kaynak: `spec/grammar/kor.ungrammar` (`Param`, `FuncDecl` alıcı kipleri, `ClassDecl`),
> `spec/diagnostics/error-registry.toml` (`E0301`–`E0365`). Nicelik kafesi ve ödünç
> kuralları bu belgede bağlayıcıdır.

## 1 · Nicelik Kafesi

### OWN-QUANT-001 · `q ∈ {0, 1, ω}`
Her bağlama bir nicelik taşır:

| `q` | Anlam | Örnek |
| --- | --- | --- |
| `0` | Derleme zamanında silinir; çalışma zamanı değeri yoktur | `unit`, `meta const`, fantom tip parametresi |
| `1` | Afin/lineer: en fazla bir kez tüketilir | `class`, `linear class`, `pinned class` |
| `ω` | Sınırsız kopyalanır | `struct`, ilkel skalerler, `str` |

Kafes `1 + 1 = ω` ile toplanır (3 değerli afin/lineer kullanım kafesi; tam dereceli QTT
değildir). `q = 0` bir değer yükseltilmeden çalışma zamanına **MUST NOT** kaçar; `sizeOf<T>()`
gibi sabitler derleme zamanında `q = ω`'ya yükselir.

### OWN-MODES-002 · `in` / `inout` / `move`
Üç parametre kipi vardır:

- `in` (varsayılan): salt-okunur ödünç; çağrılan tüketemez, atayamaz (`E0311`,
  `AssignToImmutable`).
- `inout`: dışlayıcı ödünç; çağrı yerinde açık `inout x` yazılır. `inout x: Linear`
  geçerlidir: çağrılan `x`'i tüketemez (`E0303`), `q = 1` yükümlülüğü çağıranda kalır.
- `move`: yıkıcı taşıma; zombi nesne yoktur, sonraki kullanım `E0301` (`UseAfterMove`).

Bir `class` değeri örtük kopyalanamaz (`E0302`, `ImplicitCopyOfMoveOnly`); kopya gerekiyorsa
açık `clone` çağrılır.

## 2 · Dışlayıcılık

### OWN-EXCLUSIVE-003 · Ömürsüz dışlayıcılık
Aynı bellek yoluna eşzamanlı `inout` ile `in`/`inout` erişimi **MUST NOT** bulunur
(`E0310`, `ExclusivityViolation`). Kural ömür notasyonu gerektirmez; ödünç bölgesi statik
olarak çıkarılır. Ayrık struct/class alanları (`inout body.pos` + `body.vel`) serbesttir.

### OWN-PROJECTION-004 · Kısmi alan projeksiyonu
`inout(a, b) func ...` alıcısı yalnız bildirilen alanları kilitler; bildirim dışındaki bir
alanı okumak veya yazmak `E0330` (`FieldProjectionViolation`) üretir. Kısmi projeksiyon
dışlayıcılığı alan bazında daraltır.

## 3 · Bölgeler

### OWN-REGION-CB-005 · `ρ_cb` geri çağırma bölgesi
Bir geri çağırma parametresinin içinde üretilen `T[]`, `str` veya görünüm değerleri taze
`ρ_cb` bölgesine bağlıdır. Bu değerler geri çağırmadan dışarıya **MUST NOT** kaçar: dış
değişkene atama, dönüş değeri veya kuyruk ifadesi olarak kullanım `E0365`
(`RegionEscapeViolation`) ile reddedilir. Kalıcı aktarım açık `cloneIn(outer)` ile yapılır.

### OWN-REGION-ALLOC-006 · `ρ_alloc` ayırıcı bölgesi
`with alloc = arena { ... }` bloğunda ayrılan değerler `ρ_alloc` bölgesine bağlıdır ve blok
ömrü dışına çıkamaz (`E0365`). Ayırıcı, değerin yıkımından sorumlu bölgeyi belirler; `own<T, A>`
ve `List<T, A>` ayırıcı sınıfını tipinde taşır, böylece yanlış ayırıcıya `free` imkânsızdır.

## 4 · Lineer Kaynaklar

### OWN-LINEAR-007 · Tam-bir-kez tüketim
`q = 1` kaynak her kontrol akışı yolunda tam bir kez tüketilmelidir:

- Taşıma sonrası kullanım `E0301` (`UseAfterMove`).
- Örtük kopya `E0302` (`ImplicitCopyOfMoveOnly`).
- Tüketilmeden düşme `E0303` (`UnconsumedLinearResource`).
- Dallar arasında asimetrik tüketim `E0304` (`AsymmetricLinearBranch`).

Erişilebilir herhangi bir alanı `linear` olan kapsayıcı tip de `linear` olmak zorundadır
(lineerlik bulaşır).

### OWN-PINNED-008 · `pinned` adres sabitliği
`pinned class` kurulduktan sonra taşınamaz, takas edilemez; yerinde yıkılır. Pinlenmiş bir
değerin `move` edilmesi veya yer değiştirmesi derleme hatasıdır. `pinned` alan yalnız
`pinned` kapsayıcıda yaşar. `InitSlice<T>` bu sınıfın standart örneğidir
(bkz. `REG-ALLOC-004`).

## 5 · Yıkım ve Kapsam Kapanışı

### OWN-DESTROY-009 · `destroy` sözleşmesi
`destroy` gövdesi `! never` taşır ve şu efektleri **MUST NOT** kullanır: `Lock`,
`Observability`, `Alloc.Frame`, `Foreign`, `Suspend`, `Blocking`, `Alloc.Heap`.
`Nondeterministic` de yasaktır. Tek istisna, yerel sahipli değerlerin otomatik yıkımı
içindeki `Reclaim` yeteneğidir; `Foreign` yıkımı yalnız açık `@trust_effects(Reclaim)`
beyanıyla yapılabilir. `struct` üzerinde `destroy` bildirimi `E0325`
(`DestroyOnValueStruct`) ile reddedilir.

### OWN-DEFER-010 · `defer` / `errdefer` ve dönüş anlık görüntüsü
- `defer` kayıt noktasından itibaren tüm çıkışlarda, `errdefer` yalnız hata (`throw`)
  çıkışında çalışır; iki biçim vardır, üçüncüsü yoktur.
- Kapsam kapanışları kesin LIFO sırada yürür.
- **Dönüş anlık görüntüsü:** dönüş değeri hedef yuvaya (sret) yazıldıktan sonra kapanışlar
  çalışır; kapanışlar dönüş değerini değiştiremez.
- Kapanış gövdesinden `return`, `throw`, `break`, `continue` **MUST NOT** yapılır (`E0430`,
  `ControlFlowEscapesDefer`).
- Kapanış gövdesi `! never` ve `forbids { Suspend }` taşır; hata üretebilen temizlik yerel
  `catch` ile tüketilmelidir (`E0420`, `E0430`).

## 6. İç Mutasyon ve İş Parçacığı Sınırı

### OWN-INTERIOR-011 · `@interior_mut` + `@nonSend`
`@interior_mut` bir tipin `in` parametresinin E-Graph/CSE tarafından değişmez (immutable)
okuma sayılamayacağını ve `strongly pure` kapsamına giremeyeceğini bildirir. `Trivial` yalnız
bit-kopyalanabilirliği bildirir; `@interior_mut` bir değer `ρ_cb` dışına kaçamaz (`E0365`).
`@nonSend` değer iş parçacığı/fiber/kanal sınırını geçemez (bkz. `CON-SEND-003`).
Kanonik örnek `ArenaAlloc`'tur: bump mutasyonu `in` alıcısı arkasında gizlenmez.

## 7 · Ham Parça Sahipliği

### OWN-RAWPARTS-012 · `RawParts` lineer sahipliği
`RawParts<T, A>` bir `linear class`'tır: `ptr`, `count`, `cap` ve `alloc` üçlüsünü tam bir
kez sahiplenir. Alıcıları:
`fromRawParts`/`fromRawPartsIn` (birleştir), `swapRawParts`/`restoreRawParts` (değiştir)
ve `intoRawParts` (üret). Parçalar **MUST** tam bir kez tüketilir; ikinci kullanım `E0301`,
sahiplik bırakımı `E0303` üretir. Alanlar `private`'tır; ham erişim yalnız `raw` bağlamında
ve `fromForeignParts` gibi sözleşmeli kurucularla yapılır.
