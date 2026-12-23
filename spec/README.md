# KOR Normatif Spesifikasyon Dizini

Bu dizin, KOR dili ve ara dil platformunun **izlenen (tracked) normatif spesifikasyonunu**
barındırır. `docs/` altındaki RFC'ler gerekçe ve tasarım tarihçesidir; bağlayıcı hüküm burada
yaşar.

## 1 · Yetki Hiyerarşisi

Bir çelişkide üstteki katman kazanır:

| Sıra | Konum | Rol |
| --- | --- | --- |
| 1 | `spec/grammar/`, `spec/diagnostics/` | Makine ile denetlenen yüzey: CST grameri ve teşhis kaydı |
| 2 | `spec/language/`, `spec/contracts/` | Normatif dil semantiği ve ikili sözleşmeler |
| 3 | `spec/registry/` | Kanonik ad, bit ve durum tabloları |
| 4 | `docs/rfcs/` | Gerekçe, tasarım tartışması ve tarihçe (normatif değil) |

`spec/grammar/kor.ungrammar` ve `spec/diagnostics/error-registry.toml` üretilen dosyalardır:
elle düzenlenmez, `cargo xtask codegen` ile üretilir.

Geçiş dönemi notu: CST grameri, geriye uyum için emekli yüzey biçimlerini ayrıştırmaya devam
edebilir. Bu biçimler `spec/registry/features.toml` içindeki `[retired]` bölümünde listelenir ve
normatif dil belgelerinde tanıtılmaz.

## 2 · RULE-ID Grameri

Her normatif kural kalıcı ve tekil bir kimlik taşır:

```text
[A-Z]+-[A-Z0-9]+-[0-9]{3}
```

- **Bildirim biçimi (tek geçerli biçim):** üçüncü düzey başlık, kimlikle başlar ve isteğe bağlı
  olarak ` · <başlık>` ile sürer:

  ```markdown
  ### OWN-EXCLUSIVE-001 · Ödünç çakışması
  ```

- **Denetim deseni:** `cargo xtask check-spec`, `^### ([A-Z]+-[A-Z0-9]+-[0-9]{3})\b` satırlarını
  kural bildirimi sayar. Kimlik gövdede başka yerde de anılabilir (`OWN-EXCLUSIVE-001`), ancak
  yalnızca bu başlık biçimi yeni kural tanımlar.
- **Öneki** kuralın alanını gösterir: `LEX`, `TYP`, `OWN`, `EFF`, `REG`, `CTL`, `CON`, `MEM`,
  `ABI`, `KIR`, `KBC`.
- Kimlikler **kalıcıdır**: yeniden numaralandırılmaz, geri dönüştürülmez. Bir kural emekli
  olduğunda bölümü silinir; kimliği asla başka bir kurala verilmez.

## 3 · Katkı Kuralı

1. Yeni hüküm: ilgili `spec/language/*.md` veya `spec/contracts/*.md` dosyasına yeni bir
   RULE-ID bölümü ekle.
2. Bir özelliği emekliye ayırma: onu `spec/` içindeki normatif metinden, örneklerden ve
   gramerden **kaldır**; sahibi olan RFC'nin altındaki `## Tasarım Evrimi / Göç Günlüğü`
   tablosuna bir satır ekle ve `spec/registry/features.toml` `[[retired]]` listesine
   `replaced_by` + `spec_rule` alanlarıyla kaydet.
3. RULE-ID değiştirme veya yeniden kullanma.

## 4 · Dizin Haritası

| Dosya | Kapsam | Kural öneki |
| --- | --- | --- |
| `language/lexical.md` | UTF-8 kaynak, trivia, sayısal değişmezler, metin ailesi, enterpolasyon | `LEX` |
| `language/types.md` | struct/class/enum/union, `forward`/`extend`, tipler, saf operatörler | `TYP` |
| `language/ownership.md` | Nicelik kafesi (`q`), ödünç kipleri, dışlayıcılık, bölgeler, `destroy` | `OWN` |
| `language/effects.md` | `uses`/`forbids`, hata birleşimleri, `realm`, `hold`/`release`, `Secret<T>` | `EFF` |
| `language/regions.md` | `ρ_cb` geri çağırma ve `ρ_alloc` ayırıcı bölgeleri, sıfır-kaçış | `REG` |
| `language/control-flow.md` | ifade odaklı akış, `guard`, `switch`, `try`/`catch`, `defer`, ASI | `CTL` |
| `language/concurrency.md` | `core.atomic`, `Send`/`Share`, kilitler, `CancelErr`, `Epoch`, `TaskScope` | `CON` |
| `contracts/memory-model.md` | İşaretçi cebiri, `writeInit`/`readMove`, kesin köken, `IAllocator` | `MEM` |
| `contracts/abi.md` | Yerleşimler, `dyn` yuva tablosu, `.kabi`, `kor.ws`/`kor.pkg` | `ABI` |
| `contracts/kir.md` | RVSDG düğümleri, `KirCapMask`, `KirType` etiketleri, doğrulayıcı | `KIR` |
| `contracts/kbc.md` | `KBC3` kapsayıcısı, başlık, `.kri` hash'leri, `PROOF_CERTS` | `KBC` |
| `registry/effects.toml` | Kanonik efekt bitleri, özellikler ve `realm` tanımları | — |
| `registry/features.toml` | Etkin ve emekli dil özellikleri | — |
| `registry/intrinsics.toml` | Kanonik `@intrinsic("...")` kaydı | — |

## 5 · Uyum Testleri

Dil uyum testleri bu dizinin altında **tutulmaz**. Tek konum `tests/conformance/` dizinidir:
`positive/` ve `compile_fail/` altında `kor check --json` ile sürülen `.kr` fikstürleri.
`spec/` yalnız normatif hükmü tanımlar; fikstür kopyası oluşturmak yasaktır.

## 6 · Kapılar

```sh
cargo xtask check-spec   # bu dizin: dosya varlığı, UTF-8, RULE-ID tekilliği, emekli yüzey, E-kodları, TOML
cargo xtask codegen --check
cargo xtask check-layers
```

`check-spec` şunları doğrular:

1. Zorunlu `spec/` dosyaları vardır ve geçerli UTF-8'dir.
2. Her `spec/language/*.md` ve `spec/contracts/*.md` en az bir RULE-ID tanımlar.
3. RULE-ID'ler `spec/language/` + `spec/contracts/` genelinde tekildir.
4. Normatif dil ve sözleşme belgelerinde emekli yüzey belirteci yoktur.
5. Anılan her `E0xxx` teşhis kodu `spec/diagnostics/error-registry.toml` içinde kayıtlıdır.
6. `spec/registry/*.toml` dosyaları geçerli TOML'dır.
