# Coded — aşamalı Rust uygulama planı

Kabul edilen mimari: https://chatgpt.com/space/page_6bc5759c890081918ee6c30fe5d99f09

Bu belge uygulama sırasını, teslimatları ve kanıt gereksinimlerini tanımlar. Bir aşamanın kodunun bulunması aşamanın tamamlandığı anlamına gelmez. Güncel gerçekleşen durum MIGRATION_PROGRESS.md ve özellik bazında PARITY_MATRIX.md içinde izlenir.

## Sabit kapsam ve kararlar

- Çekirdek, CLI, TUI ve masaüstü arayüzünün uygulama kodu Rust olacak.
- `coded-core` oturum, sağlayıcı, araç, izin ve agent davranışlarını paylaşacak; `coded-cli` ve `coded-desktop` bu çekirdeği kullanacak.
- Tüm yeni dosyalar mevcut `ProjectRust/` içinde kalacak. Orijinal kaynaklar ve başlangıçtaki kullanıcı değişiklikleri korunacak.
- Üretimde mevcut veri konumları kullanılacak. Eski ve Rust sürümleri aynı veriye eşzamanlı yazmayacak. Geliştirme ve testler ayrı CODED_HOME ve çalışma dizinleri kullanacak.
- egui/eframe ilk masaüstü adayıdır. Temsilî etkileşim ve görünüm kapısı geçilmeden bütün ekranları bu teknolojiyle bitirme kararı kesinleşmiş sayılmaz.
- macOS arm64/x64 DMG, Windows x64/ia32 NSIS, Linux x64/arm64 AppImage kapsamda kalacak. Derleme, çalıştırma ve kurulum kanıtları ayrı tutulacak.
- Hız, bellek, dağıtım boyutu ve güvenilirlik birlikte değerlendirilecek. Ölçülmemiş kazanç veya üzerinde anlaşılmamış sayısal eşik iddia edilmeyecek.
- Doğrulanmış eski hatalar ve güvenlik açıkları aynen kopyalanmayacak; farklar açıkça belgelenecek.
- Commit, push veya yayın bu çalışma kapsamında yapılmayacak.

## Her aşamada uygulanacak döngü

### Aşamaların özeti ve bağımlılıkları

| Aşama | Çalışır sonuç | Ön koşul | Tamamlanma kanıtı |
| --- | --- | --- | --- |
| 1. Envanter | Kaynağa bağlı kapsam ve referans davranışlar | Yok | Dosya manifestosu, özellik matrisi, referans testleri |
| 2. Veri ve temel | Ortak tipler, config ve uyumlu oturum deposu | 1 | İzole veride iki yönlü eski/Rust okuma ve yazma |
| 3. Erken masaüstü | Gerçek Rust penceresinde temsilî uçtan uca akış | 2'nin temeli; 4–5'in gerekli parçaları | Akış, seçim/kopyalama, odak, erişilebilirlik ve görsel karşılaştırma |
| 4. Sağlayıcı ve agent | Üç protokol, gerçek streaming ve agent döngüsü | 2 | Başarı, hata, iptal ve tekrar çalışma sözleşme testleri |
| 5. Araç ve izin | Yedi gerçek araç ve izin kararları | 2; entegrasyonda 4 | Dosya/süreç, sınır, reddetme ve iptal testleri |
| 6. CLI | Gerçek komutlar, pipe ve headless akış | 2, 4, 5 | Alt süreç çıkışları, stdout/NDJSON ve sinyal testleri |
| 7. TUI | Bütün terminal akışları ve etkileşimler | Ortak worker ve 6 | PTY, görsel durumlar ve terminal geri yükleme |
| 8. Tam masaüstü | Envanterdeki bütün ekranlar ve yerel durum | 3'ün geçmesi; ilgili çekirdek işlevleri | Ekran/durum, klavye, erişilebilirlik ve kalıcılık kontrolleri |
| 9. Bütünleşik kalite | Uyumlu, güvenli ve ölçülmüş uygulama | İlgili 2–8 işlevleri | Regresyonlar, hata kurtarma, güvenlik ve karşılaştırmalı ölçümler |
| 10. Teslim | Doğrulanmış release ve kurulum paketleri | 9; platform hazırlığı erken başlayabilir | Hedef başına derleme/çalıştırma/kurulum, belgeler ve nihai rapor |

Aşama 3, aşama 4–5'in gereken küçük ama gerçek parçalarıyla yürür; bu bir döngüsel tamamlanma bağımlılığı değildir. Erken masaüstü kapısı geçilene kadar bütün ekranlara yayılma bekler. Platform ve lisans incelemesi erken başlar; son paket doğrulaması aşama 10'da kapanır.

Her aşama için kod kontrol noktası, çalıştırılan komut, ortam/hedef, sonuç ve kanıt yolu kaydedilir. Bir aşama ancak kendi geçiş koşullarının tamamı sağlandığında tamamlanır; test sayısı veya derleme başarısı tek başına özellik eşdeğerliği göstermez.

1. Kaynak davranışını ve ilgili envanter satırlarını doğrula.
2. Bağımlı Rust işlevini gerçek uygulamayla tamamla.
3. Derle, ilgili testleri ve gerekli gerçek çalışma kontrolünü çalıştır.
4. Aynı girdilerle orijinal davranışa karşılaştır; farkları düzelt veya gerekçesiyle kaydet.
5. Özellik matrisi, sınırlamalar ve ilerleme belgesini aynı kontrol noktasında güncelle.

Durumlar: NOT_STARTED, IN_PROGRESS, IMPLEMENTED, VERIFIED, BLOCKED. VERIFIED yalnızca başarılı doğrulama kanıtıyla verilir. Ortam nedeniyle çalıştırılamayan bir kontrol başarılı sayılmaz. Bir dış entegrasyonun engeli bağımsız işleri durdurmaz.

## Aşama 1 — kaynak envanteri ve davranış referansı

**Bağımlılık:** yok.

**İşler:**

- İlgili bütün kaynak, yapılandırma, varlık, test ve paketleme dosyalarını kaydet; üretilmiş çıktıları ve ProjectRust dizinini hariç tut.
- CLI argümanları/çıkışları, TUI komutları/kısayolları, masaüstü ekran/durumları, sağlayıcı protokolleri, araçlar ve veri biçimlerini kaynak konumlarıyla eşleştir.
- Başlangıç Git durumunu ve dosya SHA-256 değerlerini sakla.
- Orijinal testleri ayrı veri diziniyle çalıştır; deterministik uyumluluk örnekleri ve görsel referanslar üret.
- README ile gerçek kod arasındaki farkları ve doğrulanmış eski hataları kaydet.

**Teslimat:** dokuz göç belgesi, kaynak manifestosu, özellik listesi, referans test raporu ve örnek girdiler/çıktılar.

**Geçiş koşulu:** bulunan her yetenek matriste izlenebilir; dosya koruma kontrolü geçer; çalıştırılamayan orijinal akışlar açıkça belirtilir.

## Aşama 2 — çalışma alanı, veri ve yapılandırma uyumluluğu

**Bağımlılık:** aşama 1 davranış sözleşmeleri.

**İşler:**

- Cargo çalışma alanı, hata türleri, mesaj/araç/oturum tipleri ve bağımlılık/lisans eşlemesini kur.
- Varsayılan → global → proje → CODED_CONFIG → çağıran → ortam değişkeni önceliklerini uygula.
- Sağlayıcı/mode/model katalogları, özel girdiler, enabled durumu ve doğrulamaları koru.
- Eski proje anahtarı için JavaScript UTF-16 hash davranışını, dosya adlarını ve JSON alanlarını koru.
- Oturum listeleme/açma/kaydetme/silme/fork, usage, parentId ve sıralamayı uygula.
- Atomik yazma, dosya izinleri, bozuk veri hataları ve geri kazanılabilir değişiklikleri doğrula.
- İki sürüm için tek yazıcı varsayımını başlatma ve geçiş yönergelerinde somutlaştır; mevcut eski sürecin işbirliği yapmadığı kilidin tam koruma sağladığını iddia etme.

**Teslimat:** kullanılabilir coded-core veri/config katmanı; eski biçim örnekleri; veri geçişi ve geri dönüş yönergesi.

**Geçiş koşulu:** orijinal → Rust ve Rust → orijinal okuma/yazma testleri izole kopyalarda geçer; Unicode hash, traversal, symlink, hatalı JSON ve kısmi yazma yolları değerlendirilir. Üretim verisi testlerde kullanılmaz.

## Aşama 3 — erken masaüstü ve hedef platform uygulanabilirliği

**Bağımlılık:** temel tipler/config; diğer çekirdek işleriyle örtüşebilir.

**İşler:**

- Gerçek Rust masaüstü penceresini başlat; 1200×800 başlangıç, pencere durumu ve yerel dosya diyaloglarını bağla.
- Orijinal tipografi, renkler, 280 px kenar çubuğu ve temel yerleşimi karşılaştır.
- Gerçek sağlayıcı akışı, izin diyaloğu, araç çıktısı, iptal ve oturum yeniden açmayı temsilî dikey akışta bağla.
- Metin seçme/kopyalama, çok satırlı giriş, klavye odağı, modal yakalama, kaydırma, yeniden boyutlama, açık/koyu tema ve erişilebilirlik ağacını dene.
- Windows ia32 başta olmak üzere hedeflerin framework/toolchain/yerel bağımlılık desteğini erken denetle.

**Teslimat:** çalışan dikey masaüstü akışı; orijinal/Rust karşılaştırmalı ekranlar ve etkileşim kontrol listesi; platform uygulanabilirlik tablosu.

**Geçiş koşulu:** yalnız derleme yeterli değildir. Gerçek pencere ve yukarıdaki akışlar çalıştırılmış olmalı; önemli eşdeğerlik engeli varsa alternatif saf Rust arayüzü değerlendirilmelidir. Kapsam veya kalite ölçütü sessizce azaltılmaz.

## Aşama 4 — sağlayıcılar ve agent çalışma döngüsü

**Bağımlılık:** aşama 2; masaüstü dikey akışına gerekli kısmı aşama 3 sırasında yapılır.

**İşler:**

- OpenAI uyumlu, Anthropic ve Gemini istek/yanıt ve SSE sözleşmelerini uygula.
- Akış parçalanması, Unicode, tool-call birleştirme, usage, finish/error olayları, timeout ve cancellation davranışlarını doğrula.
- OpenRouter canlı model keşfi/önbelleği, özel endpoint ve hata sonrası katalog davranışını tamamla.
- Sistem istemi, proje talimatları, modlar, tool döngüsü, adım sınırı, bağlam daraltma ve kullanım muhasebesini tamamla.
- Sınırlı kanallar, arka basınç, meşgul durumunu bırakma ve arayüzün bloklanmamasını doğrula.
- Anahtarları log/hata/debug çıktılarından çıkar; TLS doğrulamasını koru.

**Teslimat:** ortak agent/worker API; üç protokol için yerel HTTP sözleşme testleri; kimlik bilgileri varsa canlı smoke kanıtı.

**Geçiş koşulu:** başarı, bozuk yanıt, yetkilendirme hatası, kopma, iptal ve yeniden çalışma testleri geçer. Canlı doğrulama yoksa açıkça doğrulanmamış olarak kalır.

## Aşama 5 — yedi araç ve izin sistemi

**Bağımlılık:** aşama 2; agent entegrasyonu için aşama 4.

**İşler:**

- read_file, list_dir, glob, grep, write_file, edit_file, run_command davranışlarını tamamla.
- Metin/binary/boyut sınırları, satır numaraları, ignore desenleri, regex/rg fallback, tam eşleşen edit ve diff biçimini karşılaştır.
- Allowed/Denied/NeedsApproval önceliğini, oturumluk kararları ve mod değişimlerini doğrula.
- Shell çalışma dizini, ortam, çıkış kodu, stdout/stderr sınırları, timeout, alt süreç temizliği ve Windows process davranışını tamamla.
- Symlink değişim yarışı ve patolojik regex gibi güvenlik sınırlarını çöz veya etkisini ve uygulanabilir azaltımı açıkça belgele.

**Teslimat:** gerçek dosya/süreç uygulamaları ve izole entegrasyon testleri.

**Geçiş koşulu:** yedi aracın başarılı/hatalı/izin reddi/iptal yolları geçer; çalışma alanı dışına kaçış ve kaynak tüketimi kontrolleri değerlendirilir; Windows davranışı ilgili sistemde doğrulanır.

## Aşama 6 — CLI ve headless

**Bağımlılık:** aşama 2, 4 ve 5.

**İşler:**

- Gerçek çalıştırılabilir giriş noktası; help/version/argümanlar, init/models/doctor, yapılandırma ve resume yönlendirmesini tamamla.
- Piped stdin, prompt birleştirme, text ve NDJSON çıktı, stderr/progress, usage ve çıkış kodlarını koru.
- Etkileşimsiz izin politikasını, Ctrl+C/sinyal ve bozuk stdin/endpoint hatalarını uygula.
- Yerel HTTP sağlayıcısına karşı gerçek ikiliyi alt süreç olarak çalıştır.

**Teslimat:** kullanılabilir coded CLI ikilisi, argüman/çıktı karşılaştırmaları ve uçtan uca headless testleri.

**Geçiş koşulu:** özgün çağrı örnekleri ve hata kodları geçer; stdout protokolü tanı/ilerleme mesajlarıyla bozulmaz; iptal sonrası süreçler temizlenir.

## Aşama 7 — tam TUI

**Bağımlılık:** ortak worker ve CLI giriş noktası.

**İşler:**

- Orijinal dashboard, eşiklere bağlı sağ panel, durum/usage, transcript/markdown/tool/diff görünümünü uygula.
- Çok satırlı editör, geçmiş, tüm kaynak kısayolları, slash tamamlamaları ve @file önizlemesini tamamla.
- 15 slash komutu, sağlayıcı onboarding, model/mod/tema, oturum/resume/fork ve izin panellerini bağla.
- ANSI/Unicode, resize, focus, mouse/scroll ve terminalin normal/hatalı/iptalli çıkışta geri yüklenmesini doğrula.

**Teslimat:** gerçek PTY altında çalışan TUI ve boyut/durum ekran kayıtları.

**Geçiş koşulu:** kritik klavye senaryoları PTY testinden geçer; terminal raw/alternate-screen/cursor durumu her çıkışta düzelir; tamamlama komutları yanlışlıkla sağlayıcıya gönderilmez.

## Aşama 8 — tam masaüstü akışları ve yerel durum

**Bağımlılık:** aşama 3 kapısı ve ortak işlevler.

**İşler:**

- Welcome/open/create/recent, sidebar/chat/composer, settings/provider/model/mode/session/help ekranlarının bütün durumlarını tamamla.
- Gerçek config değişikliklerini agent'a uygula; autosave/resume/fork ile görünen ve gerçek mesaj durumunu tutarlı tut.
- Yerel menüler, dosya diyalogları, pencere ölçüleri/konumu ve eski tercihlerle uyumluluğu tamamla.
- Hata/boş/yükleniyor/bağlantısız/izin bekliyor durumları, geçişler ve theme kalıcılığını karşılaştır.
- Modal odak sırası, Escape, seçim/kopyalama, streaming sırasında kaydırma ve erişilebilirliği yeniden doğrula.

**Teslimat:** özellik matrisindeki tüm masaüstü akışlarının bağlı uygulaması ve karşılaştırma kanıtları.

**Geçiş koşulu:** her ekran/durum satırı kaynakla eşleştirilir; çalışmayan UI öğesi kalmaz; görsel/etkileşim farkları giderilir veya teknik gerekçesiyle kaydedilir. Erken kapı son regresyon kontrolünün yerini tutmaz.

## Aşama 9 — bütünleşik kalite, güvenlik ve performans

**Bağımlılık:** tüm kullanıcı yüzeylerinin çalışır olması.

**İşler:**

- Aynı veri/girdiyle eski ve Rust akışlarını karşılaştır; orijinal testlerin kapsadığı davranışı Rust'ta doğrula.
- Oturum/config bozulması, disk hatası, ağ kopması, izin beklerken iptal ve yoğun akış durumlarını dene.
- Credential/log, dosya/shell sınırı, TLS, kaynak sınırları ve bağımlılık risklerini incele.
- Karşılaştırılabilir iş yüklerinde açılış, bellek, CPU, streaming gecikmesi ve dağıtım boyutunu ölç; debug/release sonuçlarını karıştırma.
- Kaynak dosya koruma denetimini tekrar çalıştır.

**Teslimat:** regresyon ve güvenlik sonuçları, ölçüm yöntemi/ham veriler, açık kusur listesi.

**Geçiş koşulu:** kritik kusur kalmaz; ilgili testler geçer; ölçülmemiş değerler NOT_MEASURED olur. Kanıtsız hız/bellek iyileşmesi iddia edilmez.

## Aşama 10 — release, paketler, CI ve teslim

**Bağımlılık:** aşama 9; platform CI hazırlığı daha erken başlayabilir.

**İşler:**

- cargo fmt --all -- --check
- cargo check --workspace --all-targets
- cargo clippy --workspace --all-targets -- -D warnings
- cargo test --workspace ve cargo test --workspace --doc
- cargo build --workspace --release
- Uygun olan bench derleme, audit/deny ve uyumlu feature kombinasyonlarını doğrula.
- Her hedef için build → launch → kurulum/kaldırma kanıtını ayrı kaydet; bu ortamda çalıştırılamayan hedeflere CI doğrulama işi sağla.
- DMG/NSIS/AppImage tanımları, varlıklar, sürüm bilgisi ve yerel bağımlılıkları doğrula. İmzalama kimliği gerektiren adımları engeliyle kaydet; yayın yapma.
- README, config/geçiş/geri dönüş/kurulum/geliştirme/troubleshooting belgelerini gerçek son duruma getir.
- docs/FINAL_MIGRATION_REPORT.md oluştur; tüm test, parity, platform ve performans sayılarını kanıttan hesapla.

**Son tamamlanma koşulu:** tüm bulunan özellikler hesaba katılmış, uygulanabilir işlevler bitmiş, release ve testler geçmiş, gerçek çalışma/UI/veri uyumluluğu doğrulanmış, kritik kusur ve üretim yer tutucusu kalmamış, orijinal dosyalar korunmuş olmalı. Engelli doğrulamalar başarı sayılmaz; önemli eksikler varken tam tamamlandı denmez.

## Kanıt ve raporlama kuralları

- Parity oranı = VERIFIED özellik / toplam bulunan özellik × 100. Mevcut envanter granülerliği sırf oran yükseltmek için değiştirilmez.
- Bir test raporu sadece çalıştırıldığı kod kontrol noktası için geçerlidir; yeni kod sonrası ilgili kontroller yenilenir.
- Platform tablolarında compile/run/install sütunları ayrıdır. macOS arm64 sonucu x64 veya Windows/Linux doğrulaması sayılmaz.
- Her engel için etkilenen özellik, kesin neden, mevcut kanıt ve kalan doğrulama yazılır.
- Çalışma bağlamı devredilirse süreç kimlikleri, son başarılı komutlar, kalan işler ve veri izolasyon yolu MIGRATION_PROGRESS.md içine kaydedilir.
