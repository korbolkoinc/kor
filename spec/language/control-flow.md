# Kontrol Akışı

> Kaynak: `spec/grammar/kor.ungrammar` (`IfExpr`, `GuardStmt`, `ForExpr`, `SwitchExpr`,
> `DeferStmt` ve `try` ifadeleri), `spec/diagnostics/error-registry.toml`
> (`E0401`–`E0430`). Desen eşleme Maranget karar ağacına indirgenir.

## 1 · İfade Odaklı Akış

### CTL-EXPR-001 · Blok değeri ve ifade konumu
Her blok son ifadesiyle (tail) değer üretir. `if`, `switch`, `for ... else` ve `with` birer
ifadedir; `void` bağlamda değerleri atılır. Kaşlı parantezler `if`/`for`/`while` gövdelerinde
zorunludur.

### CTL-IF-002 · `if` / `else`
Koşul kesin `bool` (veya `if const x = opt`) olmalıdır (`E0402`, `NonBoolCondition`).
Değeri kullanılan `if` **MUST** `else` taşır (`E0401`, `IfBranchTypeMismatch`); iki dal aynı
tipte değer üretir.

### CTL-GUARD-003 · `guard`
`guard <koşul | const x = opt> else { ... }`: `else` bloğu normal akışa düşemez; `never`
tipinde olmak zorundadır (`return`, `throw`, `break`, `continue`) — aksi `E0405`
(`GuardElseMustDiverge`).

## 2 · Döngüler

### CTL-FOR-004 · `for ... else`
`for x in iterable { ... } else { ... }`: `else` bloğu döngü hiç `break` etmeden
tamamlandığında çalışır ve blok değeri üretir. Yinelenen ifade tam bir kez değerlendirilir;
gizli `0..len` sayacına iner (heap tahsisi yok). `for inout x in s` yerinde mutasyon sağlar
(salt-okunur dilimde yazma `E0311`).

### CTL-LOOP-012 · `while`, `loop`, `break`, `continue`
`while cond { ... }` koşulu bool olmalıdır (`E0402`); `loop { ... }` sonsuz döngüdür ve
değer üretmek için `break expr` kullanır. `break`/`continue` yalnız gerçek döngü gövdesinde
bulunur (`E0406`, `BreakOrContinueOutsideLoop`). `for` döngüsünde `break` değer taşımaz.

## 3 · Desen Eşleme

### CTL-SWITCH-005 · Maranget `switch`
- `case` anahtar kelimesi yoktur: `Desen => ifade` doğrudan yazılır.
- Or-deseni `|` değil **virgül** iledir: `.Timeout, .ResetByPeer => retry()`.
- Örtük fallthrough yoktur.
- Eksiksizlik `E0410` (`NonExhaustiveSwitch`), erişilemez kol `E0411`
  (`UnreachableSwitchArm`), varyant yük arite uyuşmazlığı `E0412` (`PatternArityMismatch`)
  ile reddedilir.
- Aralık desenleri `1..=5` ve negatif sınır `-3..-1` biçimindedir.

### CTL-SWITCH-MOVE-006 · `move switch` ve `when`
`move switch` yıkıcı bağlama yapar. `when` koruması yıkıcı taşımadan **önce** salt-okunur
(`in`) bağlamalarla çalışır; yalnız koruma `true` ise `move` gerçekleşir. `inout` desenleri
kaynağı yerinde ödünçler; kısmi taşıma aynı değerin başka alanını geçersiz kılar.

## 4 · Hatalar

### CTL-ERROR-007 · `try`, `throw`, `or`, `??`
- `throw expr` akışı kesin keser ve fonksiyonun hata birleşimine eklenir.
- `try expr` hatayı çağırana yayar; hata üretmeyen ifadeye `try` yazmak `E0422`
  (`RedundantTry`) üretir.
- `expr or fallback` hata durumunda tek satır yedek değer verir.
- `opt ?? fallback` null birleştirmedir; sol taraf `T?` olmalıdır (`E0408`,
  `ExpectedOptionalType`).
- Hata üreten çağrı `try` veya `catch` olmadan yutulamaz (`E0420`, `UnhandledErrorCall`).

### CTL-CATCH-008 · `catch`
`expr catch (e) => { ... }` bloğu ya hedef `T` tipinde değer üretir ya da akışı kesin keser
(`return`, `throw`, `break`, `continue`). `catch` hatayı yakalar; aynı ifadede `try` ile
birlikte yazılmaz. `CancelErr` wildcard ile yutulamaz (bkz. `EFF-CANCEL-013`).

## 5 · Kapsam Kapanışı

### CTL-DEFER-009 · `defer` / `errdefer`
İki kapanış deyimi vardır: `defer` her çıkışta, `errdefer` yalnız hata çıkışında çalışır.
Kayıt noktasından itibaren kesin LIFO sırada yürür. İçlerinden dışarıya `return`, `throw`,
`break` veya `continue` **MUST NOT** yapılır (`E0430`, `ControlFlowEscapesDefer`). Gövde
`! never` ve `forbids { Suspend }` taşır; hata üretebilen temizlik yerel `catch` ile
tüketilir. Dönüş değeri kapanışlardan önce hedef yuvaya yazılır (bkz. `OWN-DEFER-010`).

## 6 · Trap Sınırı

### CTL-TRAP-010 · `trap()`
`trap()` tipi `never`'dır ve kanonik çalışma zamanı iptal ilkelidir. Panik biçimi:
`kor panic[T<code>]: <neden> at <dosya>:<satır>:<sütun> in <fonksiyon>`. `trap` yakalanabilir
bir hata değildir; `catch_panic` benzeri bir yüzey yoktur. `assert`, `assertMsg`, `panic`,
`expectEq`, `Option.unwrap()` ve sınır dışı indeks erişimi `trap()` üzerinden raporlanır.

## 7 · Otomatik Noktalı Virgül (ASI)

### CTL-ASI-011 · Deterministik ASI
1. Satır sonu bir ifadeyi doğal olarak kapatabiliyorsa ve sonraki anlamlı token devam
   ettirici değilse deyim kapanır.
2. Devam ettirici token'lar: `.`, `?.`, `=>`, `|>`, `where`, `else`, `catch` ve ikili
   operatörler (`+`, `*`, `/`, `%`, `+%`, `-%`, `*%`, `+|`, `-|`, `*|`, `+?`, `-?`, `*?`,
   `/?`, `<<`, `>>`, `<`, `<=`, `>`, `>=`, `==`, `!=`, `&&`, `||`, `&`, `|`, `^`, `??`,
   `or`).
3. `return`, `break`, `continue`, `throw` sonrası yeni satır deyimi kesin kapatır.
4. **Satır başı `-` daima tekildir:** `a\n-b` ve `a\n- b` iki ayrı deyimdir; ikili çıkarma
   oluşmaz. İkili çıkarma satır kırılacaksa `-` önceki satırın sonunda kalır:
   `const diff = a -\n b`.
5. **İmza başlığında ASI kapalıdır:** `{` veya `=>` öncesine kadar parametre listeleri,
   jenerik sınırlar, dönüş tipi ve `uses`/`forbids`/`where` son ekleri satır sonuyla
   kapanmaz.
