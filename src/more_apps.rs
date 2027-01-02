//! "More from Highbough": a quiet menu entry that lists up to three related
//! apps from the same maker, one line each, with a button that opens the
//! Microsoft Store (or the app's web page where it is not in the Store yet).
//! Factory-owned: keep this file as-is in every app, like `rate.rs`.
//!
//! Rules (owner, 2026-12-14):
//! - shown only in a menu (the footer or settings link opens it) and, where
//!   it fits, as one line in a finished state (`finished_hint`);
//! - never a pop-up on its own, never a badge, never repeated;
//! - no network call: the buttons hand a link to Windows and nothing is sent
//!   from the app.
//!
//! Wiring: `more: crate::more_apps::MoreApps` in `App`, built with
//! `MoreApps::new("<slug>")`; call `more.set_lang(code)` with the app's
//! language code (`"de"`, `"zh-Hans"`, a Windows locale such as `"pt-BR"`,
//! or `None` for English) when it changes; `more.link(ui)` next to the
//! feedback link; `more.show(ctx)` once per frame next to `feedback.show`;
//! optionally, in an app with a hint (`HINTS`), add
//! `pub more_hint: crate::more_apps::HintState` (with `#[serde(default)]`) to
//! `Settings`, call `offer_hint`/`hide_hint` when a run ends and
//! `finished_hint` in the result bar.
//!
//! Adding an app or changing the pairs: edit `APPS` and `GROUPS` below in
//! the template, then copy the file to the apps that carry it.

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::theme;

/// Language order of every `[&str; 14]` below: En De Fr Es It Pt Nl Pl Tr Ru
/// Ja Ko Zh-Hans Zh-Hant.
type Lines = [&'static str; 14];

struct Entry {
    slug: &'static str,
    /// The name shown (the Store name, shortened).
    name: &'static str,
    /// Microsoft Store id (not the Partner Center GUID), once it is live there.
    store: Option<&'static str>,
    /// Web page for an app that is not in the Store yet.
    page: &'static str,
    /// What it does, one line.
    line: Lines,
}

/// Related apps: an app lists the other members of its group(s), in order,
/// up to three, without repeats. Edit with the owner's pairs table.
/// The free one-time tools lead with an ongoing-use app that is live in the Store
/// (owner, 2026-12-15, P-023 and P-032), then their own kind.
const GROUPS: &[&[&str]] = &[
    &["mp3-converter", "dual-audio", "phone-mirror"],
    &["stl-viewer", "phone-mirror"],
    &["mp3-converter", "audio-to-text", "app-audio-recorder", "dual-audio"],
    &["startup-monitor", "battery-tray", "network-monitor", "cipher-watch"],
    &["stl-viewer", "heic-webp-converter", "legacy-doc-converter", "pub-opener"],
    &["desk-authenticator", "cipher-watch", "browser-picker"],
];

const MAX_SHOWN: usize = 3;

const APPS: &[Entry] = &[
    Entry {
        slug: "mp3-converter",
        name: "MP4 to MP3 & Audio Converter",
        store: Some("XP99D661MJWKBX"),
        page: "https://highbough.org/",
        line: [
            "Turns video and audio into MP3, M4A, WAV or FLAC, offline.",
            "Wandelt Video und Audio offline in MP3, M4A, WAV oder FLAC um.",
            "Convertit vidéo et audio en MP3, M4A, WAV ou FLAC, hors ligne.",
            "Convierte vídeo y audio a MP3, M4A, WAV o FLAC, sin conexión.",
            "Converte video e audio in MP3, M4A, WAV o FLAC, offline.",
            "Converte vídeo e áudio em MP3, M4A, WAV ou FLAC, offline.",
            "Zet video en audio offline om naar MP3, M4A, WAV of FLAC.",
            "Zamienia wideo i dźwięk na MP3, M4A, WAV lub FLAC, offline.",
            "Video ve sesi çevrimdışı MP3, M4A, WAV veya FLAC'e dönüştürür.",
            "Преобразует видео и аудио в MP3, M4A, WAV или FLAC без интернета.",
            "動画や音声をMP3、M4A、WAV、FLACにオフラインで変換します。",
            "동영상과 오디오를 MP3, M4A, WAV, FLAC로 오프라인 변환해요.",
            "离线将视频和音频转换为 MP3、M4A、WAV 或 FLAC。",
            "離線將影片和音訊轉換為 MP3、M4A、WAV 或 FLAC。",
        ],
    },
    Entry {
        slug: "phone-mirror",
        name: "Phone Mirror for PC",
        store: Some("XP9D124LG6TW8R"),
        page: "https://highbough.org/",
        line: [
            "Show your iPhone, iPad or Mac screen on your PC over Wi-Fi.",
            "Zeigen Sie den Bildschirm Ihres iPhone, iPad oder Mac per WLAN auf Ihrem PC.",
            "Affichez l'écran de votre iPhone, iPad ou Mac sur votre PC en Wi-Fi.",
            "Muestra la pantalla de tu iPhone, iPad o Mac en tu PC por Wi-Fi.",
            "Mostra lo schermo di iPhone, iPad o Mac sul tuo PC via Wi-Fi.",
            "Mostre o ecrã do seu iPhone, iPad ou Mac no PC através de Wi-Fi.",
            "Toon het scherm van je iPhone, iPad of Mac via wifi op je pc.",
            "Pokaż ekran iPhone'a, iPada lub Maca na swoim komputerze przez Wi-Fi.",
            "iPhone, iPad veya Mac ekranınızı Wi-Fi üzerinden bilgisayarınızda gösterin.",
            "Показывайте экран iPhone, iPad или Mac на ПК по Wi-Fi.",
            "iPhone、iPad、Mac の画面を Wi-Fi 経由で PC に表示します。",
            "iPhone, iPad 또는 Mac 화면을 Wi-Fi로 PC에 표시하세요.",
            "通过 Wi-Fi 在电脑上显示 iPhone、iPad 或 Mac 的屏幕。",
            "透過 Wi-Fi 在電腦上顯示 iPhone、iPad 或 Mac 的螢幕。",
        ],
    },
    Entry {
        slug: "audio-to-text",
        name: "Transcribe Audio & Video to Text",
        store: Some("XPDKJ42945CFQF"),
        page: "https://transcribe.highbough.org/",
        line: [
            "Turns recordings, meetings and videos into text, offline.",
            "Macht aus Aufnahmen, Meetings und Videos Text, offline.",
            "Transforme enregistrements, réunions et vidéos en texte, hors ligne.",
            "Convierte grabaciones, reuniones y vídeos en texto, sin conexión.",
            "Trasforma registrazioni, riunioni e video in testo, offline.",
            "Transforma gravações, reuniões e vídeos em texto, offline.",
            "Zet opnames, vergaderingen en video's offline om in tekst.",
            "Zamienia nagrania, spotkania i wideo w tekst, offline.",
            "Kayıtları, toplantıları ve videoları çevrimdışı metne dönüştürür.",
            "Превращает записи, встречи и видео в текст без интернета.",
            "録音、会議、動画をオフラインでテキストに変換します。",
            "녹음, 회의, 동영상을 오프라인으로 텍스트로 바꿔요.",
            "离线将录音、会议和视频转为文字。",
            "離線將錄音、會議和影片轉為文字。",
        ],
    },
    Entry {
        slug: "app-audio-recorder",
        name: "App Audio Recorder",
        store: None,
        page: "https://recorder.highbough.org/",
        line: [
            "Records the sound of one app, not the whole PC.",
            "Nimmt den Ton einer einzelnen App auf, nicht den ganzen PC.",
            "Enregistre le son d'une seule app, pas de tout le PC.",
            "Graba el sonido de una sola app, no de todo el PC.",
            "Registra l'audio di una sola app, non di tutto il PC.",
            "Grava o som de uma só app, não de todo o PC.",
            "Neemt het geluid van één app op, niet van de hele pc.",
            "Nagrywa dźwięk jednej aplikacji, a nie całego komputera.",
            "Tüm bilgisayarı değil, tek bir uygulamanın sesini kaydeder.",
            "Записывает звук одного приложения, а не всего компьютера.",
            "PC全体ではなく、1つのアプリの音だけを録音します。",
            "PC 전체가 아니라 앱 하나의 소리만 녹음해요.",
            "只录制某一个应用的声音，而不是整台电脑。",
            "只錄製單一應用程式的聲音，而不是整台電腦。",
        ],
    },
    Entry {
        slug: "dual-audio",
        name: "Dual Audio",
        store: Some("9PJ4S66X6KKQ"),
        page: "https://highbough.org/",
        line: [
            "Plays your PC's sound on two devices at once.",
            "Spielt den PC-Ton gleichzeitig auf zwei Geräten ab.",
            "Joue le son du PC sur deux appareils à la fois.",
            "Reproduce el sonido del PC en dos dispositivos a la vez.",
            "Riproduce l'audio del PC su due dispositivi insieme.",
            "Reproduz o som do PC em dois dispositivos ao mesmo tempo.",
            "Speelt het geluid van je pc op twee apparaten tegelijk af.",
            "Odtwarza dźwięk komputera na dwóch urządzeniach naraz.",
            "Bilgisayarın sesini aynı anda iki cihazda çalar.",
            "Воспроизводит звук компьютера сразу на двух устройствах.",
            "PCの音を2台のデバイスで同時に再生します。",
            "PC 소리를 두 기기에서 동시에 재생해요.",
            "让电脑的声音同时从两个设备播放。",
            "讓電腦的聲音同時從兩個裝置播放。",
        ],
    },
    Entry {
        slug: "startup-monitor",
        name: "Startup Monitor",
        store: Some("XPFM599W3TCFZQ"),
        page: "https://startupmonitor.highbough.org/",
        line: [
            "Times every start-up app and shows what slowed your boot.",
            "Misst jede Autostart-App und zeigt, was den Start bremst.",
            "Chronomètre chaque app de démarrage et montre ce qui ralentit.",
            "Mide cada app de inicio y muestra qué ralentiza el arranque.",
            "Misura ogni app all'avvio e mostra cosa rallenta.",
            "Mede cada app de arranque e mostra o que atrasa o arranque.",
            "Meet elke opstart-app en toont wat het opstarten vertraagt.",
            "Mierzy każdą aplikację przy starcie i pokazuje, co spowalnia.",
            "Her başlangıç uygulamasını ölçer, açılışı neyin yavaşlattığını gösterir.",
            "Замеряет каждое приложение автозапуска и показывает, что тормозит.",
            "起動時のアプリを一つずつ計測し、遅くしている原因を示します。",
            "시작 앱마다 시간을 재서 부팅을 느리게 하는 원인을 보여줘요.",
            "为每个启动项计时，显示是什么拖慢了开机。",
            "為每個啟動項計時，顯示是什麼拖慢了開機。",
        ],
    },
    Entry {
        slug: "battery-tray",
        name: "Battery Tray",
        store: Some("XPFM8FP1XGZG7G"),
        page: "https://highbough.org/",
        line: [
            "Shows the battery level of your Bluetooth headphones, mouse and keyboard.",
            "Zeigt den Akkustand deiner Bluetooth-Kopfhörer, Maus und Tastatur.",
            "Affiche la batterie de vos écouteurs, souris et clavier Bluetooth.",
            "Muestra la batería de tus auriculares, ratón y teclado Bluetooth.",
            "Mostra la batteria di cuffie, mouse e tastiera Bluetooth.",
            "Mostra a bateria dos seus auscultadores, rato e teclado Bluetooth.",
            "Toont het batterijniveau van je Bluetooth-koptelefoon, muis en toetsenbord.",
            "Pokazuje poziom baterii słuchawek, myszy i klawiatury Bluetooth.",
            "Bluetooth kulaklık, fare ve klavyenizin pil seviyesini gösterir.",
            "Показывает заряд Bluetooth-наушников, мыши и клавиатуры.",
            "Bluetoothのヘッドホン、マウス、キーボードの電池残量を表示します。",
            "Bluetooth 헤드폰, 마우스, 키보드의 배터리 잔량을 보여줘요.",
            "显示蓝牙耳机、鼠标和键盘的电量。",
            "顯示藍牙耳機、滑鼠和鍵盤的電量。",
        ],
    },
    Entry {
        slug: "network-monitor",
        name: "WiFi Network Monitor",
        store: Some("XPFLZXVNF5WMVM"),
        page: "https://networkmonitor.highbough.org/",
        line: [
            "Watches your Wi-Fi from the tray: ping, quality and drops.",
            "Überwacht dein WLAN im Infobereich: Ping, Qualität und Aussetzer.",
            "Surveille votre Wi-Fi depuis la barre : ping, qualité et coupures.",
            "Vigila tu Wi-Fi desde la bandeja: ping, calidad y cortes.",
            "Controlla il Wi-Fi dall'area di notifica: ping, qualità e cadute.",
            "Vigia o seu Wi-Fi a partir da bandeja: ping, qualidade e quedas.",
            "Bewaakt je wifi vanuit het systeemvak: ping, kwaliteit en uitval.",
            "Pilnuje Wi-Fi z zasobnika: ping, jakość i zrywanie połączenia.",
            "Wi-Fi'nizi tepsiden izler: ping, kalite ve kopmalar.",
            "Следит за Wi-Fi из трея: пинг, качество и обрывы.",
            "タスクトレイからWi-Fiを監視します。ping、品質、切断を確認できます。",
            "트레이에서 Wi-Fi를 지켜봐요. 핑, 품질, 끊김을 확인할 수 있어요.",
            "在托盘中监视 Wi-Fi：延迟、质量和掉线。",
            "在系統匣中監看 Wi-Fi：延遲、品質和斷線。",
        ],
    },
    Entry {
        slug: "cipher-watch",
        name: "Cipher Watch",
        store: Some("XPFBZ2C60JCQ85"),
        page: "https://cipherwatch.highbough.org/",
        line: [
            "Shows which apps use encryption that quantum computers could break.",
            "Zeigt, welche Apps Verschlüsselung nutzen, die Quantencomputer knacken könnten.",
            "Montre quelles apps utilisent un chiffrement que les ordinateurs quantiques pourraient casser.",
            "Muestra qué apps usan cifrado que los ordenadores cuánticos podrían romper.",
            "Mostra quali app usano una cifratura che i computer quantistici potrebbero violare.",
            "Mostra que apps usam cifragem que os computadores quânticos poderiam quebrar.",
            "Toont welke apps versleuteling gebruiken die quantumcomputers kunnen kraken.",
            "Pokazuje, które aplikacje używają szyfrowania, które komputery kwantowe mogłyby złamać.",
            "Hangi uygulamaların kuantum bilgisayarların kırabileceği şifreleme kullandığını gösterir.",
            "Показывает, какие приложения используют шифрование, которое могут взломать квантовые компьютеры.",
            "量子コンピューターに破られかねない暗号を使うアプリを表示します。",
            "양자 컴퓨터가 깰 수 있는 암호화를 쓰는 앱을 보여줘요.",
            "显示哪些应用使用了量子计算机可能破解的加密。",
            "顯示哪些應用程式使用了量子電腦可能破解的加密。",
        ],
    },
    Entry {
        slug: "stl-viewer",
        name: "3D Viewer",
        store: Some("XP9LKWNB4DM35P"),
        page: "https://highbough.org/",
        line: [
            "Opens STL, 3MF, OBJ and GLB models in a second.",
            "Öffnet STL-, 3MF-, OBJ- und GLB-Modelle in einer Sekunde.",
            "Ouvre des modèles STL, 3MF, OBJ et GLB en une seconde.",
            "Abre modelos STL, 3MF, OBJ y GLB en un segundo.",
            "Apre modelli STL, 3MF, OBJ e GLB in un secondo.",
            "Abre modelos STL, 3MF, OBJ e GLB num segundo.",
            "Opent STL-, 3MF-, OBJ- en GLB-modellen in een seconde.",
            "Otwiera modele STL, 3MF, OBJ i GLB w sekundę.",
            "STL, 3MF, OBJ ve GLB modellerini bir saniyede açar.",
            "Открывает модели STL, 3MF, OBJ и GLB за секунду.",
            "STL、3MF、OBJ、GLBのモデルを一瞬で開きます。",
            "STL, 3MF, OBJ, GLB 모델을 1초 만에 열어요.",
            "一秒内打开 STL、3MF、OBJ 和 GLB 模型。",
            "一秒內開啟 STL、3MF、OBJ 和 GLB 模型。",
        ],
    },
    Entry {
        slug: "heic-webp-converter",
        name: "HEIC & WebP Converter",
        store: Some("XPFNHX62V1T4DN"),
        page: "https://heicconverter.highbough.org/",
        line: [
            "Converts HEIC, WebP and AVIF photos to JPG or PNG, offline.",
            "Wandelt HEIC-, WebP- und AVIF-Fotos offline in JPG oder PNG um.",
            "Convertit les photos HEIC, WebP et AVIF en JPG ou PNG, hors ligne.",
            "Convierte fotos HEIC, WebP y AVIF a JPG o PNG, sin conexión.",
            "Converte foto HEIC, WebP e AVIF in JPG o PNG, offline.",
            "Converte fotografias HEIC, WebP e AVIF em JPG ou PNG, offline.",
            "Zet HEIC-, WebP- en AVIF-foto's offline om naar JPG of PNG.",
            "Zamienia zdjęcia HEIC, WebP i AVIF na JPG lub PNG, offline.",
            "HEIC, WebP ve AVIF fotoğraflarını çevrimdışı JPG veya PNG'ye dönüştürür.",
            "Преобразует фото HEIC, WebP и AVIF в JPG или PNG без интернета.",
            "HEIC、WebP、AVIFの写真をJPGやPNGにオフラインで変換します。",
            "HEIC, WebP, AVIF 사진을 JPG나 PNG로 오프라인 변환해요.",
            "离线将 HEIC、WebP 和 AVIF 照片转换为 JPG 或 PNG。",
            "離線將 HEIC、WebP 和 AVIF 照片轉換為 JPG 或 PNG。",
        ],
    },
    Entry {
        slug: "legacy-doc-converter",
        name: "Legacy Document Converter",
        store: Some("XP9KJP95ZX2ZKZ"),
        page: "https://legacydocs.highbough.org/",
        line: [
            "Converts old WordPerfect, Works and Lotus 1-2-3 files so they open today.",
            "Wandelt alte WordPerfect-, Works- und Lotus-1-2-3-Dateien in heute lesbare Formate um.",
            "Convertit d'anciens fichiers WordPerfect, Works et Lotus 1-2-3 en formats actuels.",
            "Convierte antiguos archivos de WordPerfect, Works y Lotus 1-2-3 a formatos actuales.",
            "Converte vecchi file WordPerfect, Works e Lotus 1-2-3 in formati attuali.",
            "Converte ficheiros antigos do WordPerfect, Works e Lotus 1-2-3 em formatos atuais.",
            "Zet oude WordPerfect-, Works- en Lotus 1-2-3-bestanden om naar formaten van nu.",
            "Zamienia stare pliki WordPerfect, Works i Lotus 1-2-3 na dzisiejsze formaty.",
            "Eski WordPerfect, Works ve Lotus 1-2-3 dosyalarını bugün açılan biçimlere dönüştürür.",
            "Преобразует старые файлы WordPerfect, Works и Lotus 1-2-3 в современные форматы.",
            "古いWordPerfect、Works、Lotus 1-2-3のファイルを今の形式に変換します。",
            "오래된 WordPerfect, Works, Lotus 1-2-3 파일을 지금 열 수 있는 형식으로 바꿔요.",
            "将旧的 WordPerfect、Works 和 Lotus 1-2-3 文件转换为如今能打开的格式。",
            "將舊的 WordPerfect、Works 和 Lotus 1-2-3 檔案轉換為現今能開啟的格式。",
        ],
    },
    Entry {
        slug: "pub-opener",
        name: "PUB Opener",
        store: None,
        page: "https://pubopener.highbough.org/",
        line: [
            "Opens Publisher .pub files without Publisher and saves them as PDF.",
            "Öffnet Publisher-.pub-Dateien ohne Publisher und speichert sie als PDF.",
            "Ouvre les fichiers Publisher .pub sans Publisher et les enregistre en PDF.",
            "Abre archivos .pub de Publisher sin Publisher y los guarda como PDF.",
            "Apre i file .pub di Publisher senza Publisher e li salva come PDF.",
            "Abre ficheiros .pub do Publisher sem o Publisher e guarda-os como PDF.",
            "Opent Publisher-.pub-bestanden zonder Publisher en bewaart ze als pdf.",
            "Otwiera pliki .pub programu Publisher bez Publishera i zapisuje je jako PDF.",
            "Publisher .pub dosyalarını Publisher olmadan açar ve PDF olarak kaydeder.",
            "Открывает файлы Publisher .pub без Publisher и сохраняет их в PDF.",
            "Publisherなしで.pubファイルを開き、PDFとして保存します。",
            "Publisher 없이 .pub 파일을 열고 PDF로 저장해요.",
            "无需 Publisher 即可打开 .pub 文件并保存为 PDF。",
            "無需 Publisher 即可開啟 .pub 檔案並儲存為 PDF。",
        ],
    },
    Entry {
        slug: "desk-authenticator",
        name: "Authenticator",
        store: Some("XPFBGXDN547P7K"),
        page: "https://authenticator.highbough.org/",
        line: [
            "Two-factor codes on your PC, kept offline and locked with Windows Hello.",
            "Zwei-Faktor-Codes auf deinem PC, offline und mit Windows Hello gesperrt.",
            "Codes à deux facteurs sur votre PC, hors ligne et verrouillés par Windows Hello.",
            "Códigos de dos factores en tu PC, sin conexión y protegidos con Windows Hello.",
            "Codici a due fattori sul PC, offline e protetti da Windows Hello.",
            "Códigos de dois fatores no PC, offline e protegidos com o Windows Hello.",
            "Tweestapscodes op je pc, offline en vergrendeld met Windows Hello.",
            "Kody dwuskładnikowe na komputerze, offline i zablokowane Windows Hello.",
            "İki adımlı doğrulama kodları bilgisayarınızda, çevrimdışı ve Windows Hello ile kilitli.",
            "Коды двухфакторной защиты на ПК: офлайн и под защитой Windows Hello.",
            "2段階認証コードをPCにオフラインで保管し、Windows Helloで保護します。",
            "2단계 인증 코드를 PC에 오프라인으로 두고 Windows Hello로 잠가요.",
            "两步验证码保存在电脑上，离线使用，并由 Windows Hello 锁定。",
            "兩步驟驗證碼保存在電腦上，離線使用，並由 Windows Hello 鎖定。",
        ],
    },
    Entry {
        slug: "browser-picker",
        name: "Browser Picker",
        store: Some("XP8C1R1TMPBW1L"),
        page: "https://browserpicker.highbough.org/",
        line: [
            "Lets you choose which browser opens each link.",
            "Lässt dich wählen, welcher Browser jeden Link öffnet.",
            "Vous laisse choisir quel navigateur ouvre chaque lien.",
            "Te deja elegir qué navegador abre cada enlace.",
            "Ti lascia scegliere quale browser apre ogni link.",
            "Deixa-o escolher que navegador abre cada ligação.",
            "Laat je kiezen welke browser elke link opent.",
            "Pozwala wybrać, która przeglądarka otwiera każdy link.",
            "Her bağlantıyı hangi tarayıcının açacağını seçmenizi sağlar.",
            "Позволяет выбрать, какой браузер открывает каждую ссылку.",
            "リンクごとに開くブラウザーを選べます。",
            "링크마다 어떤 브라우저로 열지 고를 수 있어요.",
            "让你选择用哪个浏览器打开每个链接。",
            "讓你選擇用哪個瀏覽器開啟每個連結。",
        ],
    },
];

/// One line shown in a finished state: which app it points at and the words.
#[allow(dead_code)] // only the apps that show a hint use it
struct Hint {
    /// The app that shows it.
    from: &'static str,
    /// The app it points at (it must have a Store id).
    to: &'static str,
    line: Lines,
    /// "Don't show again".
    dismiss: Lines,
}

#[allow(dead_code)]
const HINTS: &[Hint] = &[Hint {
    from: "mp3-converter",
    to: "dual-audio",
    line: [
        "Listening with someone? Dual Audio plays your PC's sound on two headphones at once.",
        "Hört ihr zu zweit? Dual Audio spielt den PC-Ton auf zwei Kopfhörern gleichzeitig ab.",
        "Vous écoutez à deux ? Dual Audio diffuse le son du PC dans deux casques à la fois.",
        "¿Escuchas con alguien? Dual Audio reproduce el sonido del PC en dos auriculares a la vez.",
        "Ascolti in compagnia? Dual Audio riproduce l'audio del PC su due cuffie insieme.",
        "A ouvir com alguém? O Dual Audio reproduz o som do PC em dois auscultadores ao mesmo tempo.",
        "Luister je samen? Dual Audio speelt het geluid van je pc op twee koptelefoons tegelijk af.",
        "Słuchasz z kimś? Dual Audio odtwarza dźwięk komputera na dwóch parach słuchawek naraz.",
        "Biriyle birlikte mi dinliyorsunuz? Dual Audio bilgisayarın sesini aynı anda iki kulaklıkta çalar.",
        "Слушаете вдвоём? Dual Audio выводит звук компьютера сразу на две пары наушников.",
        "誰かと一緒に聴きますか？ Dual AudioはPCの音を2台のヘッドホンで同時に再生します。",
        "누군가와 함께 듣나요? Dual Audio는 PC 소리를 두 헤드폰에서 동시에 재생해요.",
        "和别人一起听？Dual Audio 可让电脑声音同时从两副耳机播放。",
        "和別人一起聽？Dual Audio 可讓電腦聲音同時從兩副耳機播放。",
    ],
    dismiss: [
        "Don't show again",
        "Nicht mehr anzeigen",
        "Ne plus afficher",
        "No volver a mostrar",
        "Non mostrare più",
        "Não mostrar novamente",
        "Niet meer tonen",
        "Nie pokazuj ponownie",
        "Bir daha gösterme",
        "Больше не показывать",
        "今後表示しない",
        "다시 표시하지 않기",
        "不再显示",
        "不再顯示",
    ],
}];

/// What is remembered about the finished-state hint. Local only.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct HintState {
    /// Opened or dismissed: never shown again.
    #[serde(default)]
    pub closed: bool,
    /// The local day (`yyyymmdd`) the hint was last shown.
    #[serde(default)]
    pub shown_day: String,
}

/// The menu's own words.
struct Words {
    link: &'static str,
    intro: &'static str,
    store: &'static str,
    page: &'static str,
    close: &'static str,
}

const WORDS: [Words; 14] = [
    Words { link: "More from Highbough", intro: "Small Windows apps from the same maker. These buttons only open the Store or a web page; this app sends nothing.", store: "Open in Store", page: "Details", close: "Close" },
    Words { link: "Mehr von Highbough", intro: "Kleine Windows-Apps vom selben Hersteller. Die Schaltflächen öffnen nur den Store oder eine Webseite; diese App sendet nichts.", store: "Im Store öffnen", page: "Details", close: "Schließen" },
    Words { link: "Plus de Highbough", intro: "De petites apps Windows du même éditeur. Ces boutons ouvrent seulement le Store ou une page web ; cette app n'envoie rien.", store: "Ouvrir dans le Store", page: "Détails", close: "Fermer" },
    Words { link: "Más de Highbough", intro: "Pequeñas apps de Windows del mismo creador. Los botones solo abren la Store o una página web; esta app no envía nada.", store: "Abrir en la Store", page: "Detalles", close: "Cerrar" },
    Words { link: "Altro da Highbough", intro: "Piccole app Windows dello stesso autore. I pulsanti aprono solo lo Store o una pagina web; questa app non invia nulla.", store: "Apri nello Store", page: "Dettagli", close: "Chiudi" },
    Words { link: "Mais da Highbough", intro: "Pequenas apps Windows do mesmo autor. Os botões apenas abrem a Store ou uma página web; esta app não envia nada.", store: "Abrir na Store", page: "Detalhes", close: "Fechar" },
    Words { link: "Meer van Highbough", intro: "Kleine Windows-apps van dezelfde maker. De knoppen openen alleen de Store of een webpagina; deze app verstuurt niets.", store: "Openen in de Store", page: "Details", close: "Sluiten" },
    Words { link: "Więcej od Highbough", intro: "Małe aplikacje na Windows od tego samego autora. Przyciski tylko otwierają Store lub stronę internetową; ta aplikacja nic nie wysyła.", store: "Otwórz w Store", page: "Szczegóły", close: "Zamknij" },
    Words { link: "Highbough'tan daha fazlası", intro: "Aynı geliştiricinin küçük Windows uygulamaları. Düğmeler yalnızca Store'u veya bir web sayfasını açar; bu uygulama hiçbir şey göndermez.", store: "Store'da aç", page: "Ayrıntılar", close: "Kapat" },
    Words { link: "Ещё от Highbough", intro: "Небольшие приложения для Windows от того же разработчика. Кнопки лишь открывают Store или веб-страницу; это приложение ничего не отправляет.", store: "Открыть в Store", page: "Подробнее", close: "Закрыть" },
    Words { link: "Highboughのその他のアプリ", intro: "同じ開発元の小さなWindowsアプリです。ボタンはStoreまたはWebページを開くだけで、このアプリは何も送信しません。", store: "Storeで開く", page: "詳細", close: "閉じる" },
    Words { link: "Highbough의 다른 앱", intro: "같은 개발자의 작은 Windows 앱이에요. 버튼은 Store나 웹페이지만 열고, 이 앱은 아무것도 보내지 않아요.", store: "Store에서 열기", page: "자세히", close: "닫기" },
    Words { link: "Highbough 的更多应用", intro: "同一开发者的小型 Windows 应用。按钮只会打开应用商店或网页，本应用不会发送任何内容。", store: "在应用商店中打开", page: "详情", close: "关闭" },
    Words { link: "Highbough 的更多應用程式", intro: "同一開發者的小型 Windows 應用程式。按鈕只會開啟市集或網頁，本應用程式不會傳送任何內容。", store: "在市集中開啟", page: "詳細資料", close: "關閉" },
];

/// Index into the 14-language arrays for a code (`de`, `pt-BR`,
/// `zh-Hant-TW`, ...). Unknown languages get English (0).
fn lang_index(code: &str) -> usize {
    let lower = code.to_ascii_lowercase();
    let mut parts = lower.split(['-', '_']);
    let language = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    match language {
        "de" => 1,
        "fr" => 2,
        "es" => 3,
        "it" => 4,
        "pt" => 5,
        "nl" => 6,
        "pl" => 7,
        "tr" => 8,
        "ru" => 9,
        "ja" => 10,
        "ko" => 11,
        "zh" if rest.iter().any(|p| ["hant", "tw", "hk", "mo"].contains(p)) => 13,
        "zh" => 12,
        _ => 0,
    }
}

fn entry(slug: &str) -> Option<&'static Entry> {
    APPS.iter().find(|e| e.slug == slug)
}

/// The apps to list for `slug`: the other members of its groups, in order,
/// no repeats, at most `MAX_SHOWN`.
fn related(slug: &str) -> Vec<&'static Entry> {
    let mut out: Vec<&'static Entry> = Vec::new();
    for group in GROUPS.iter().filter(|g| g.contains(&slug)) {
        for other in group.iter().filter(|o| **o != slug) {
            if let Some(e) = entry(other)
                && out.len() < MAX_SHOWN
                && !out.iter().any(|x| x.slug == e.slug)
            {
                out.push(e);
            }
        }
    }
    out
}

/// The Store link: opens the Store app on the product's page. `from` is the
/// slug of the app showing the panel; it becomes the campaign id
/// (`cid=more-<slug>`) so Store installs can be traced to this panel.
fn store_url(id: &str, from: &str) -> String {
    format!("ms-windows-store://pdp/?productid={id}&cid=more-{from}")
}

/// Where a button for `e` goes: the Store when it is live there, else its page.
fn target(e: &Entry, from: &str) -> String {
    match e.store {
        Some(id) => store_url(id, from),
        None => e.page.to_owned(),
    }
}

/// Hands `target` (a Store link or web page) to the shell.
/// Not through explorer.exe: that reads the `?` and `=` of the address as its
/// own arguments and opens the Documents folder instead.
fn open(target: &str) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let target: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    // SAFETY: both strings are NUL-terminated and outlive the call.
    unsafe {
        ShellExecuteW(None, w!("open"), PCWSTR(target.as_ptr()), None, None, SW_SHOWNORMAL);
    }
}

pub struct MoreApps {
    slug: &'static str,
    lang: usize,
    open: bool,
    /// The finished-state hint is on screen (this window only).
    hint: bool,
}

impl MoreApps {
    pub fn new(slug: &'static str) -> Self {
        Self { slug, lang: 0, open: false, hint: false }
    }

    /// The app's language code, whenever it changes (and once at start).
    pub fn set_lang(&mut self, code: &str) {
        self.lang = lang_index(code);
    }

    fn words(&self) -> &'static Words {
        &WORDS[self.lang]
    }

    /// The menu entry. Draws nothing for an app with no related apps.
    /// Returns true on the frame it was clicked (a flyout can then close).
    pub fn link(&mut self, ui: &mut egui::Ui) -> bool {
        if related(self.slug).is_empty() {
            return false;
        }
        let text = egui::RichText::new(self.words().link)
            .font(egui::FontId::new(12.5, egui::FontFamily::Proportional))
            .color(ui.visuals().hyperlink_color);
        let clicked = ui
            .add(egui::Label::new(text).sense(egui::Sense::click()))
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked();
        if clicked {
            self.open = true;
        }
        clicked
    }

    /// A run just ended well: put the hint up, if this app has one, it was
    /// never closed and no window has shown it today (`today` is the local
    /// day, `yyyymmdd`). Returns true when `state` changed and the settings
    /// should be saved.
    #[allow(dead_code)]
    pub fn offer_hint(&mut self, state: &mut HintState, today: &str) -> bool {
        if self.hint || state.closed || state.shown_day == today || self.hint_entry().is_none() {
            return false;
        }
        self.hint = true;
        state.shown_day = today.to_owned();
        true
    }

    /// Take the hint away (a run with failures, a cancelled run, or another
    /// line is asking).
    #[allow(dead_code)]
    pub fn hide_hint(&mut self) {
        self.hint = false;
    }

    /// Whether the hint is on screen.
    #[allow(dead_code)]
    pub fn hint_visible(&self) -> bool {
        self.hint
    }

    #[allow(dead_code)]
    fn hint_entry(&self) -> Option<(&'static Hint, &'static str)> {
        let hint = HINTS.iter().find(|h| h.from == self.slug)?;
        Some((hint, entry(hint.to)?.store?))
    }

    /// Paints the hint, if it is up: one line, "Open in Store" and "Don't
    /// show again". Either one ends it for good. Returns true when `state`
    /// changed and the settings should be saved.
    #[allow(dead_code)]
    pub fn finished_hint(&mut self, ui: &mut egui::Ui, state: &mut HintState) -> bool {
        if !self.hint || state.closed {
            return false;
        }
        let Some((hint, id)) = self.hint_entry() else { return false };
        let p = theme::palette(ui.ctx());
        let font = egui::FontId::new(12.5, egui::FontFamily::Proportional);
        ui.add(egui::Label::new(egui::RichText::new(hint.line[self.lang]).font(font.clone()).color(p.text)).wrap());
        ui.add_space(4.0);
        let (mut store, mut dismiss) = (false, false);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let button = egui::Button::new(egui::RichText::new(self.words().store).font(font.clone()).color(p.text))
                .fill(p.control)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(8)
                .min_size(egui::vec2(0.0, 28.0));
            store = focusable(ui, button, p.accent);
            let button = egui::Button::new(egui::RichText::new(hint.dismiss[self.lang]).font(font.clone()).color(p.muted))
                .frame(false)
                .min_size(egui::vec2(0.0, 28.0));
            dismiss = focusable(ui, button, p.accent);
        });
        if store {
            open(&store_url(id, &format!("{}-{}", hint.from, hint.to)));
        }
        if store || dismiss {
            state.closed = true;
            self.hint = false;
        }
        store || dismiss
    }

    /// The menu itself, as a modal over the window. Call every frame.
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let slug = self.slug;
        let apps = related(slug);
        let p = theme::palette(ctx);
        let words = self.words();
        let lang = self.lang;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("more-apps"))
            .frame(theme::card(p).inner_margin(egui::Margin::same(20)))
            .show(ctx, |ui| {
                ui.set_width((ui.ctx().content_rect().width() - 80.0).clamp(260.0, 460.0));
                ui.label(
                    egui::RichText::new(words.link)
                        .font(egui::FontId::new(20.0, theme::semibold()))
                        .color(p.text),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(words.intro)
                            .font(egui::FontId::new(12.5, egui::FontFamily::Proportional))
                            .color(p.muted),
                    )
                    .wrap(),
                );
                ui.add_space(10.0);
                for e in &apps {
                    ui.separator();
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(e.name).family(theme::semibold()).size(15.0).color(p.text));
                    ui.add(egui::Label::new(egui::RichText::new(e.line[lang]).color(p.muted)).wrap());
                    ui.add_space(4.0);
                    let label = if e.store.is_some() { words.store } else { words.page };
                    let button = egui::Button::new(egui::RichText::new(label).color(p.text))
                        .fill(p.control)
                        .stroke(egui::Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .min_size(egui::vec2(0.0, 32.0));
                    if ui.add(button).clicked() {
                        open(&target(e, slug));
                    }
                    ui.add_space(6.0);
                }
                ui.add_space(6.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let button = egui::Button::new(egui::RichText::new(words.close).color(p.text))
                        .fill(p.control)
                        .stroke(egui::Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .min_size(egui::vec2(0.0, 32.0));
                    if ui.add(button).clicked() {
                        close = true;
                    }
                });
            });
        if close || modal.should_close() {
            self.open = false;
        }
    }
}

/// Adds `button` with a ring while it has keyboard focus (its own fill and
/// stroke hide egui's). True when clicked.
#[allow(dead_code)]
fn focusable(ui: &mut egui::Ui, button: egui::Button<'_>, ring: egui::Color32) -> bool {
    let response = ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            8.0,
            egui::Stroke::new(2.0, ring),
            egui::StrokeKind::Outside,
        );
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_a_line_in_every_language_and_a_place_to_go() {
        for e in APPS {
            for (i, line) in e.line.iter().enumerate() {
                assert!(!line.trim().is_empty(), "{} language {i} is empty", e.slug);
            }
            // Not the same sentence everywhere: at most a couple may match English.
            let same = e.line.iter().skip(1).filter(|l| **l == e.line[0]).count();
            assert!(same <= 1, "{} is untranslated in {same} languages", e.slug);
            match e.store {
                Some(id) => assert!(
                    (id.len() == 12 || id.len() == 14) && id.chars().all(|c| c.is_ascii_alphanumeric() && !c.is_ascii_lowercase()),
                    "{}: {id} is not a Store id",
                    e.slug
                ),
                None => assert!(e.page.starts_with("https://"), "{} has no page", e.slug),
            }
        }
        for w in &WORDS {
            for t in [w.link, w.intro, w.store, w.page, w.close] {
                assert!(!t.trim().is_empty());
            }
        }
    }

    #[test]
    fn groups_only_name_known_apps_and_each_app_lists_up_to_three_others() {
        for group in GROUPS {
            for slug in *group {
                assert!(entry(slug).is_some(), "{slug} is not in APPS");
            }
        }
        for e in APPS {
            let list = related(e.slug);
            assert!(!list.is_empty(), "{} has no related apps", e.slug);
            assert!(list.len() <= MAX_SHOWN);
            assert!(list.iter().all(|o| o.slug != e.slug), "{} lists itself", e.slug);
        }
        let slugs: Vec<&str> = related("cipher-watch").iter().map(|e| e.slug).collect();
        assert_eq!(slugs, ["startup-monitor", "battery-tray", "network-monitor"]);
        let slugs: Vec<&str> = related("mp3-converter").iter().map(|e| e.slug).collect();
        assert_eq!(slugs, ["dual-audio", "phone-mirror", "audio-to-text"]);
        let slugs: Vec<&str> = related("stl-viewer").iter().map(|e| e.slug).collect();
        assert_eq!(slugs, ["phone-mirror", "heic-webp-converter", "legacy-doc-converter"]);
        assert_eq!(related("an-app-not-listed").len(), 0);
    }

    #[test]
    fn language_codes_map_like_the_rest_of_the_factory() {
        assert_eq!(lang_index("en"), 0);
        assert_eq!(lang_index("de"), 1);
        assert_eq!(lang_index("pt-BR"), 5);
        assert_eq!(lang_index("zh-Hans"), 12);
        assert_eq!(lang_index("zh-Hant"), 13);
        assert_eq!(lang_index("zh-TW"), 13);
        assert_eq!(lang_index("sv-SE"), 0);
    }

    #[test]
    fn links_are_store_deep_links_or_https_and_nothing_else() {
        assert_eq!(
            store_url("XP99D661MJWKBX", "stl-viewer"),
            "ms-windows-store://pdp/?productid=XP99D661MJWKBX&cid=more-stl-viewer"
        );
        for e in APPS {
            let t = target(e, "mp3-converter");
            let store = t.starts_with("ms-windows-store://pdp/?productid=");
            assert!(store || t.starts_with("https://"), "{t}");
            // every Store link carries the campaign id of the app showing the panel
            assert_eq!(store, e.store.is_some());
            assert!(!store || t.ends_with("&cid=more-mp3-converter"), "{t}");
        }
    }

    #[test]
    fn the_free_tools_lead_with_an_ongoing_app_that_is_live_in_the_store() {
        for slug in ["stl-viewer", "mp3-converter"] {
            let first = related(slug)[0];
            assert!(first.store.is_some(), "{slug} leads with {}, which has no Store id", first.slug);
            assert!(["phone-mirror", "dual-audio"].contains(&first.slug));
        }
    }

    #[test]
    fn hints_point_at_store_apps_and_are_translated() {
        for h in HINTS {
            assert!(entry(h.from).is_some());
            assert!(entry(h.to).is_some_and(|e| e.store.is_some()), "{} has no Store id", h.to);
            for lines in [&h.line, &h.dismiss] {
                assert!(lines.iter().all(|l| !l.trim().is_empty()));
                assert!(lines.iter().skip(1).all(|l| *l != lines[0]));
            }
        }
    }

    #[test]
    fn the_hint_and_the_panel_are_counted_apart() {
        assert_eq!(
            store_url("9PJ4S66X6KKQ", "mp3-converter-dual-audio"),
            "ms-windows-store://pdp/?productid=9PJ4S66X6KKQ&cid=more-mp3-converter-dual-audio"
        );
        let transcribe = entry("audio-to-text").unwrap();
        assert_eq!(
            target(transcribe, "mp3-converter"),
            "ms-windows-store://pdp/?productid=XPDKJ42945CFQF&cid=more-mp3-converter"
        );
    }

    #[test]
    fn the_hint_shows_once_a_day_and_never_after_it_is_closed() {
        let mut state = HintState::default();
        let mut first = MoreApps::new("mp3-converter");
        assert!(first.offer_hint(&mut state, "20270102"));
        assert!(first.hint_visible());
        // It stays in that window; another window the same day has none.
        assert!(!first.offer_hint(&mut state, "20270102"));
        assert!(first.hint_visible());
        let mut second = MoreApps::new("mp3-converter");
        assert!(!second.offer_hint(&mut state, "20270102"));
        assert!(!second.hint_visible());
        assert!(second.offer_hint(&mut state, "20270103"));
        second.hide_hint();
        assert!(!second.hint_visible());
        state.closed = true;
        assert!(!MoreApps::new("mp3-converter").offer_hint(&mut state, "20270104"));
        assert!(!MoreApps::new("stl-viewer").offer_hint(&mut HintState::default(), "20270102"));
    }
}
