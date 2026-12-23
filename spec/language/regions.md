# Bölgeler

> Kaynak: `spec/diagnostics/error-registry.toml` (`E0310`, `E0320`, `E0365`) ve
> `spec/language/ownership.md` (`OWN-REGION-CB-005`, `OWN-REGION-ALLOC-006`). KOR'da
> ömür notasyonu yoktur; bölgeler adlandırılmış statik bölgelerdir.

## 1 · Bölge Modeli

### REG-MODEL-001 · Bölge taşıyan referans
Her ödünç, dilim, işaretçi ve görünüm değeri bir bölgeye bağlıdır. Bölge çıkarımı
sözdizimsel değil, sahiplik ve ayırıcı bağlamından gelir. Kullanıcı ömür parametresi
yazmaz; `struct` içinde dilim saklamak isteyen kod ya sahipli tip (`String`, `List<T>`)
ya da ayırıcı-taşıyan `own<T, A>` kullanır.

## 2 · Geri Çağırma Bölgesi `ρ_cb`

### REG-CB-002 · Sözcüksel geri çağırma bölgesi
Her geri çağırma parametresi taze bir `ρ_cb` açar. Geri çağırma, oluşturulduğu andaki
bağlamı sözcüksel olarak yakalar; daha dar bir `with` bloğundan dönen kapanış ana bağlamda
yetki yükseltemez. `T[]`, `str` ve görünüm değerleri `ρ_cb` içinde üretildiğinde bu bölgeye
bağlanır ve çağrı bittiğinde ölür.

### REG-CB-ESCAPE-003 · Sıfır-kaçış
`ρ_cb` ya da `ρ_alloc` içinde üretilen bir referans:

- dış kapsamlı bir değişkene atanamaz,
- dönüş değeri olamaz,
- kuyruk ifadesi olarak kullanılamaz,
- bölge dışında yaşayan bir `struct` alanına saklanamaz.

İhlal `E0365` (`RegionEscapeViolation`) ile reddedilir. Yerel dilim kaçışı `E0320`
(`EscapingLocalSlice`) ayrıca raporlanır. Kalıcı kopya için açık `cloneIn(outer)`
zorunludur; kural hiçbir gizli kopya üretmez.

## 3 · Ayırıcı Bölgesi `ρ_alloc`

### REG-ALLOC-004 · Ayırıcı-bağlı bölge
`with alloc = e { ... }` bloğu `ρ_alloc` açar; içinde ayrılan her değer bu bölgeye aittir ve
blok bitince yıkılır. `List<T, A>` ve `own<T, A>` ayırıcıyı tipinde taşıdığı için yıkım her
zaman doğru ayırıcıya gider. `ArenaAlloc` `@interior_mut` + `@nonSend`'dir; `in` alıcısı
değişmez okuma sayılamaz (`OWN-INTERIOR-011`).

### REG-ARENA-005 · `Arena.withAlloc` ve `Arena.scope()`
`Arena.withAlloc(op)` `ρ_alloc` bölgesini geri çağırma boyunca açar. `forbids { Suspend,
Spawn }` **hem** dış `withAlloc` imzasında **hem** callback tipinde bulunur:
`op: fn(in alloc: ArenaAlloc): R ! Err uses Ef forbids { Suspend, Spawn }`. Callback
içinde `Arena.reset()` veya `destroy()` çağrısı `E0310` (`ExclusivityViolation`) üretir:
aktif ödünç altında arena durumu değiştirilemez.

`Arena.scope()` `yield ArenaAlloc` erişimcisidir; `hold` ile bağlandığında
`while held: realm Unsuspended` daraltması uygular ve blok sonunda `resetTo(mark)` LIFO
çalışır.

### REG-ARENA-ASYNC-006 · Tek-fiber asenkron arena
Tek fiber tarafından sahiplenilen asenkron arena için ayrı `withAsyncAlloc` tanımlanabilir:
`@nonShare` + `@nonSend`, `forbids { Spawn }`. Bu bölge iki iş parçacığına yayılamaz.

## 4 · Sabitlenmiş Yığın

### REG-INITSLICE-007 · `InitSlice<T>` `pinned class`
`InitSlice<T>` yerinde büyüyen yığın dilimidir ve `pinned class`'tır: kurulduktan sonra
`move`/`swap` edilemez. Kapasite doluysa kaybı olmayan `tryPush(move item): T?` çağrılır:
başarıda `null`, dolulukta `item` sahibiyle geri döner. Yerinde büyüme adresi değiştirmez.

## 5 · Sağlamlık

### REG-SOUND-008 · Sıfır-kaçış sağlamlığı
Bir bölgeye bağlı değer o bölgeden kaçamıyorsa, bölge sonunda serbest bırakılan bellek için
dangling referans oluşamaz. Bu değişmez üç mekanizmayla korunur: (1) ayırıcı tip üzerinden
taşınır, (2) bölge parametresi çıkarımı kaçışı yakalar, (3) `@interior_mut` E-Graph/CSE
tarafından saf okuma sayılmaz. Değişmezi bozan her öneri `E0365` kapısından geçmek
zorundadır.
