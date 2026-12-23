# Eşzamanlılık

> Kaynak: `spec/grammar/kor.ungrammar` (`Attr`, `FuncDecl` efekt tümcesi),
> `spec/diagnostics/error-registry.toml` (`E0601`–`E0622`) ve `spec/registry/effects.toml`
> (`Atomic`, `Lock`, `Spawn`, `Suspend` bitleri).

## 1 · Atomik Bellek

### CON-ATOMIC-001 · `core.atomic` ve `Atomic` efekti
`Atomic<T>` yalnız desteklenen skaler genişliklerde tanımlıdır (`E0619`,
`UnsupportedAtomicType`). Atomik işlemler `Atomic` efekti taşır; bu bit `Lock`'tan
**ayrıdır**: kilitsiz atomik işlem `Lock` tüketmez, kilit altında atomik işlem ikisini de
tüketir. `core.atomic` modülü `atomic.load/store/swap/fetch_*/cas_*`, işaretçi varyantları
ve `atomic.fence`/`atomic.compiler_fence` ilkellerini `@intrinsic("...")` ile bildirir;
bilinmeyen veya hatalı içsel ad `E0622` (`InvalidIntrinsic`) üretir.

### CON-ORDER-002 · Açık sıralama
Her atomik işlem açık `Ordering` argümanı **MUST** taşır (`E0618`,
`MissingAtomicOrdering`). Sıralama derleme zamanı sabiti olmalı ve işleme uygun olmalıdır
(`E0620`, `InvalidAtomicOrdering`): `.relaxed`, `.acquire`, `.release`, `.acqRel`, `.seqCst`.
`release` yalnız yazan, `acquire` yalnız okuyan işlemlerde geçerlidir.

## 2 · `Send` / `Share` Kafesi

### CON-SEND-003 · `Send`
`Send`, bir değerin görev/iş parçacığı sınırını **move** ile geçebilmesidir. `@nonSend`
işaretli tip (ör. `ArenaAlloc`) bu sınırı geçemez (`E0615`, `NonSendAcrossFiber`).
Kanal, fiber ve `spawn` sınırları `Send` ister.

### CON-SHARE-004 · `Share`
`Share`, bir referansın birden çok iş parçacığı tarafından **eşzamanlı** ödünç alınabilmesidir.
Paylaşılamayan referans iş parçacığı sınırında çoğaltılamaz (`E0616`, `NonShareAcrossThread`).
Kafes: `Share` referanslar için `Send`'den daha güçlüdür; `@interior_mut` tip `Share` olamaz.

### CON-THREADLOCAL-005 · `@thread_local`
`@thread_local` yalnız geçerli hedef, tip, başlatıcı ve slot sayısıyla kullanılır
(`E0621`, `InvalidThreadLocal`). Değer her iş parçacığında ayrı kurulur; `Send` gerektirmez.

## 3 · Kilitler

### CON-LOCK-006 · Tek-bit `Lock` efekti
Kilitleme tek bir `Lock` bitiyle modellenir; sayısal kilit sırası parametresi dil yüzeyinde
yoktur. `Mutex<T>` ve `OsMutex<T>` `withLock` / `withLockPair` ile kullanılır; `hold`/`release`
kiralaması `while held: realm LockBody` daraltması sağlar. Kilit edinim zinciri statik olarak
denetlenir; çakışan iç içe edinim `E0601` (`LockRankOrderViolation`) üretir. Kilit gövdesi
içinde `Suspend` yasaktır.

## 4 · İptal

### CON-CANCEL-007 · `CancelToken` / `CancelErr`
`CancelToken` iptal sinyalini taşır; iptal edilen işlem `CancelErr` döndürür. `CancelErr`
wildcard ile yutulamaz (`E0606`, `CancelErrWildcardForbidden`). İptal edilebilir kritik
bölge `uninterruptible` olarak işaretlenir; `defer`/`errdefer` içinde iptal noktası
bulunamaz.

## 5 · Epoch ve Kanal

### CON-EPOCH-008 · `Epoch` (EBR) ve `Seqlock`
`Epoch` tabanlı geri kazanım (EBR) emekli düğümleri tüm aktif korumalardan eski olana kadar
serbest bırakmaz. `EpochGuard` `forbids { Suspend, Blocking }` taşır. `Seqlock<T: Pod>`
sıralı sayaç ile okur; okuyucu `relaxed` atomik kelime yükleri kullanır ve sayaç değiştiyse
yeniden dener.

### CON-CHANNEL-009 · `SpscRing`, `MpmcQueue`, `Channel`
`SpscRing<T>` tek üretici/tek tüketici, `MpmcQueue<T>` çok üretici/çok tüketici, `Channel<T>`
ise kanal arayüzüdür. Halka tampon `head`/`count` ile yürür ve `distToEnd = Cap - head`
her `Cap >= 1` için taşmasızdır. `& (Cap - 1)` bit-mask hızlı yolu yalnız `Pow2RingBuffer`
içindir: `where meta Cap >= 1 && (Cap & (Cap - 1)) == 0`.

## 6 · Yapısal Görevler

### CON-SCOPE-010 · `TaskScope`
`TaskScope` (ve `scope (s)` blok biçimi) içinde başlatılan tüm görevler tamamlanmadan veya
iptal edilmeden çıkmaz; öksüz görev yoktur. `MainThread` yeteneği gerektiren fonksiyon arka plan görevinden
çağrılamaz (`E0610`, `MainThreadAffinityBreach`).

### CON-ISOLATED-012 · `isolated class`
`isolated class` durumu seri posta kutusundan geçer; iç alana dışarıdan referans veya
işaretçi kaçırılamaz (`E0604`, `IsolatedStateEscape`). Öz-yeniden-giriş (self-reentrancy)
yasaktır.

## 7 · Deterministik Simülasyon

### CON-SIM-011 · `SimRuntime --seed`
`Suspend`, `Clock` ve `Rand` içeren testler tek 64-bit tohumla (`kor test --seed 0x...`,
`SimRuntime --seed`) çalıştırıldığında fiber sıralaması, zamanlayıcı ve rastgelelik tüm
işletim sistemlerinde bit-birebir aynı olay izini (`traceHash`) üretir. Bu, ajan ve üçüncü
taraf katkıları için 0-flake kabul kapısıdır.
