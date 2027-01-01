'use strict';
// Every text of the app in other languages. The English text is the key. {name} is filled in when the text is shown.
const LANGUAGES = { en: 'English', tr: 'Türkçe', fr: 'Français', es: 'Español' };
const WORDS = { tr: {
  // Left column
  'Folders': 'Klasörler', 'Added by you': 'Eklediklerin', 'Choose a folder': 'Klasör seç', 'Practice': 'Alıştırma', 'Demo files': 'Deneme dosyaları',
  'Downloads': 'İndirilenler', 'Pictures': 'Resimler', 'Videos': 'Videolar', 'Music': 'Müzik', 'Desktop': 'Masaüstü', 'Documents': 'Belgeler',
  'Remove from this list. Files stay where they are.': 'Bu listeden kaldır. Dosyalar yerinde kalır.', 'Remove {name} from this list': 'Listeden kaldır: {name}', 'Use + to add a folder.': 'Klasör eklemek için + tuşuna bas.',
  'This session': 'Bu oturum', 'Moved to Recycle Bin': 'Geri Dönüşüm Kutusunda', '{n} deleted': '{n} silindi', '{n} kept': '{n} tutuldu', '{size} in total': 'Toplam {size}',
  '{n} file moved to the Recycle Bin since you started': 'Başından beri Geri Dönüşüm Kutusuna {n} dosya taşındı', '{n} files moved to the Recycle Bin since you started': 'Başından beri Geri Dönüşüm Kutusuna {n} dosya taşındı',
  'Settings': 'Ayarlar', 'Settings (Ctrl+,)': 'Ayarlar (Ctrl+,)',
  // Toolbar
  'Choose folder': 'Klasör seç', 'Undo': 'Geri al', 'Undo (Ctrl+Z)': 'Geri al (Ctrl+Z)', 'Show in folder': 'Klasörde göster', 'Review deleted files': 'Silinen dosyalara bak',
  'Show first': 'Önce göster', 'Newest files': 'En yeni dosyalar', 'Oldest files': 'En eski dosyalar', 'Biggest files': 'En büyük dosyalar', 'Minimize': 'Simge durumuna küçült', 'Maximize': 'Ekranı kapla', 'Close': 'Kapat',
  // Files
  'Pick a folder to clean out': 'Temizlenecek klasörü seç',
  'Folders are on the left. Swipe left to delete a file, right to keep it. Deleted files go to the Recycle Bin.': 'Klasörler solda. Dosyayı silmek için sola, tutmak için sağa kaydır. Silinen dosyalar Geri Dönüşüm Kutusuna gider.',
  'File types': 'Dosya türleri', 'All': 'Tümü', 'Photos': 'Fotoğraflar', 'Sounds': 'Sesler', 'Other': 'Diğer',
  'Delete': 'Sil', 'Keep': 'Tut', '{n} bytes': '{n} bayt', '{n} file': '{n} dosya', '{n} files': '{n} dosya', '{type} file': '{type} dosyası', 'No file type': 'Türü yok',
  '{n} file left, {size}': '{n} dosya kaldı, {size}', '{n} files left, {size}': '{n} dosya kaldı, {size}', 'Show {n} kept before': 'Önceden tutulan {n} dosyayı göster',
  'Size of the strip below': 'Alttaki şeridin boyu', 'Drag to resize. Double-click to reset.': 'Boyutlandırmak için sürükle. Sıfırlamak için çift tıkla.', 'Files left, in order': 'Kalan dosyalar, sırayla',
  '{n} file left out: hidden, system, linked or online-only.': '{n} dosya dışarıda bırakıldı: gizli, sistem, bağlantı veya yalnızca çevrimiçi.', '{n} files left out: hidden, system, linked or online-only.': '{n} dosya dışarıda bırakıldı: gizli, sistem, bağlantı veya yalnızca çevrimiçi.',
  'Nothing left of this type. Showing all files.': 'Bu türden dosya kalmadı. Tüm dosyalar gösteriliyor.',
  '{name} was not deleted. {why}': '{name} silinmedi. {why}', '{n} file was not deleted. {why}': '{n} dosya silinmedi. {why}', '{n} files were not deleted. {why}': '{n} dosya silinmedi. {why}',
  '{name} was not put back. {why}': '{name} geri konmadı. {why}', '{n} file was not put back. {why}': '{n} dosya geri konmadı. {why}', '{n} files were not put back. {why}': '{n} dosya geri konmadı. {why}',
  // Search, filters, selecting
  'Search names': 'Adlarda ara', 'Search names (Ctrl+F)': 'Adlarda ara (Ctrl+F)', 'Clear the search': 'Aramayı temizle', 'Quick filters': 'Hızlı filtreler',
  'Older than 6 months': '6 aydan eski', 'Not changed in the last 6 months': 'Son 6 ayda değişmemiş', 'Over 100 MB': '100 MB üstü', 'Files larger than 100 MB': '100 MB\'tan büyük dosyalar', 'Old installers': 'Eski kurulumlar', 'Setup files older than 30 days': '30 günden eski kurulum dosyaları',
  'No files match': 'Eşleşen dosya yok', '{n} file is hidden by your search or filters.': 'Araman veya filtrelerin {n} dosyayı gizliyor.', '{n} files are hidden by your search or filters.': 'Araman veya filtrelerin {n} dosyayı gizliyor.', 'Show all files': 'Tüm dosyaları göster',
  'Select': 'Seç', 'Selected files': 'Seçilen dosyalar', '{n} selected, {size}': '{n} seçildi, {size}', 'Click files below to select them': 'Seçmek için aşağıdaki dosyalara tıkla', 'Select all': 'Tümünü seç', 'Select none': 'Seçimi kaldır', 'Cancel': 'Vazgeç',
  'Delete {n} file?': '{n} dosya silinsin mi?', 'Delete {n} files?': '{n} dosya silinsin mi?', '{size} in total.': 'Toplam {size}.',
  // Duplicates
  'Find duplicates': 'Kopyaları bul', 'Duplicates': 'Kopyalar', 'Comparing files': 'Dosyalar karşılaştırılıyor', 'No duplicates in this folder.': 'Bu klasörde kopya yok.', 'Back to the files': 'Dosyalara dön',
  'Identical files side by side. Click one to change what happens to it.': 'Aynı dosyalar yan yana. Ne olacağını değiştirmek için birine tıkla.', '{n} identical files, {size} each': '{n} aynı dosya, her biri {size}',
  'Delete {n} file, {size}': '{n} dosyayı sil, {size}', 'Delete {n} files, {size}': '{n} dosyayı sil, {size}', 'One copy always stays. Choose another one to keep first.': 'Bir kopya her zaman kalır. Önce tutulacak başka bir kopya seç.',
  // Previews
  'No preview for this file.': 'Bu dosya için önizleme yok.', 'No preview for this type.': 'Bu tür için önizleme yok.', 'This file is empty.': 'Bu dosya boş.', 'Opening the file': 'Dosya açılıyor',
  'Previews are off for this type. Turn them on in Settings.': 'Bu tür için önizleme kapalı. Ayarlar\'dan açabilirsin.', 'No preview. The file may be damaged or locked with a password.': 'Önizleme yok. Dosya bozuk veya parolalı olabilir.',
  'This video type cannot be played here.': 'Bu video türü burada oynatılamıyor.', 'This sound type cannot be played here.': 'Bu ses türü burada çalınamıyor.', 'Press Play to listen.': 'Dinlemek için Oynat\'a bas.',
  'Play or pause (Space)': 'Oynat veya duraklat (Boşluk)', 'Play': 'Oynat', 'Pause': 'Duraklat', 'Up and Down arrow keys skip 5 seconds': 'Yukarı ve aşağı oklar 5 saniye atlar', 'Sound (M)': 'Ses (M)', 'Volume': 'Ses düzeyi', 'Mute': 'Sesi kapat', 'Unmute': 'Sesi aç', 'Muted': 'Sessiz',
  'This is the start of a longer document.': 'Bu, daha uzun bir belgenin başı.', 'Chart or diagram': 'Grafik veya diyagram', 'Showing the first {n} of {all} slides.': '{all} slaytın ilk {n} tanesi gösteriliyor.', 'This sheet is empty.': 'Bu sayfa boş.',
  'Showing the first {n} rows.': 'İlk {n} satır gösteriliyor.', 'Showing the first {n} of {all} sheets.': '{all} sayfanın ilk {n} tanesi gösteriliyor.', 'This is the start of the book.': 'Bu, kitabın başı.', 'Showing the first {n} files.': 'İlk {n} dosya gösteriliyor.', 'A password is needed to unpack this.': 'Bunu açmak için parola gerekiyor.',
  '{n} file inside, {size} when unpacked': 'İçinde {n} dosya, açılınca {size}', '{n} files inside, {size} when unpacked': 'İçinde {n} dosya, açılınca {size}',
  // Deleted files
  '{name}: all sorted': '{name}: hepsi tamam', 'Deleted files': 'Silinen dosyalar', 'Put back': 'Geri koy', 'Put back {name}': 'Geri koy: {name}', '{size}, from {folder}': '{size}, klasör: {folder}',
  '{n} file in the Recycle Bin, {size}. Empty the bin to free up the space.': 'Geri Dönüşüm Kutusunda {n} dosya, {size}. Yer açmak için kutuyu boşalt.', '{n} files in the Recycle Bin, {size}. Empty the bin to free up the space.': 'Geri Dönüşüm Kutusunda {n} dosya, {size}. Yer açmak için kutuyu boşalt.',
  'No files here. Files inside its subfolders are not shown.': 'Burada dosya yok. Alt klasörlerdeki dosyalar gösterilmez.', 'You have already decided on every file here.': 'Buradaki her dosyaya zaten karar verdin.', 'Nothing was deleted.': 'Hiçbir şey silinmedi.',
  // Settings
  'Close settings': 'Ayarları kapat', 'Appearance': 'Görünüm', 'Preferences': 'Tercihler', 'Keyboard': 'Klavye', 'About': 'Hakkında', 'Changes apply right away.': 'Değişiklikler hemen uygulanır.',
  'Theme': 'Tema', 'Accent color': 'Vurgu rengi', 'Light': 'Açık', 'Dark': 'Koyu', 'Same as Windows': 'Windows ile aynı', 'Violet': 'Mor', 'Blue': 'Mavi', 'Cyan': 'Turkuaz', 'Amber': 'Kehribar', 'Graphite': 'Grafit', 'Custom': 'Özel', 'Choose a color': 'Renk seç', 'Choose a custom accent color': 'Özel vurgu rengi seç',
  'Practice mode': 'Alıştırma modu', 'Shows Demo files in the left column, for trying the app without touching your own files.': 'Sol sütunda Deneme dosyalarını gösterir. Kendi dosyalarına dokunmadan uygulamayı denersin.',
  'Look for updates': 'Güncellemeleri ara', 'Asks GitHub for a newer version when the app opens. Nothing about you or your files is sent.': 'Uygulama açılınca GitHub\'a yeni sürüm var mı diye sorar. Sen ve dosyaların hakkında hiçbir şey gönderilmez.',
  'Remember kept files': 'Tutulan dosyaları hatırla', 'Files you keep stay hidden the next time you open the folder. A file that changed comes up again.': 'Tuttuğun dosyalar klasörü bir daha açtığında gizli kalır. Değişen dosya yeniden gelir.', 'Language': 'Dil',
  'File previews': 'Dosya önizlemeleri', 'All file previews': 'Tüm dosya önizlemeleri', 'Shows what is inside a file. Types that are off show only their icon.': 'Dosyanın içini gösterir. Kapalı türlerde yalnızca simge görünür.',
  'Excel and tables': 'Excel ve tablolar', 'Text and code': 'Metin ve kod', 'txt, json, html, and other files with plain text': 'txt, json, html ve düz metin içeren diğer dosyalar', 'E-books': 'E-kitaplar', 'Archives': 'Arşivler', 'Fonts': 'Yazı tipleri',
  'These work while a file is on screen.': 'Bunlar ekranda bir dosya varken çalışır.', 'Select several files below': 'Aşağıda birden çok dosya seç', 'Click': 'Tık', 'Space': 'Boşluk', 'Play or pause': 'Oynat veya duraklat', 'Skip 5 seconds, or scroll a document': '5 saniye atla veya belgeyi kaydır', 'Sound on or off': 'Sesi aç veya kapat', 'Open settings': 'Ayarları aç',
  'Opens in your browser': 'Tarayıcında açılır',
  'More to come...': 'Yenileri yolda...',
  'Other apps': 'Diğer uygulamalar', 'More from Mei. Free and open source.': 'Mei’den başka uygulamalar. Ücretsiz ve açık kaynak.', 'The Windows services app, rebuilt: fast, clear, and with search. Start, stop, undo changes and save snapshots.': 'Windows hizmetler uygulaması, yeniden yapıldı: hızlı, sade ve aramalı. Başlat, durdur, değişiklikleri geri al ve anlık görüntü kaydet.', 'View on GitHub': 'GitHub’da gör',
  'Top bar': 'Üst çubuk', 'Choose what is shown above your files. This hides only buttons, never files.': 'Dosyalarının üstünde nelerin görüneceğini seç. Yalnızca düğmeler gizlenir, dosyalar asla gizlenmez.', 'Search and filters': 'Arama ve filtreler', 'Tools': 'Araçlar', 'When this is off, click a type again to see all files.': 'Bu kapalıyken tüm dosyaları görmek için türe yeniden tıkla.', 'When this is off, Ctrl+F is off too.': 'Bu kapalıyken Ctrl+F de kapalıdır.', 'Ctrl+click on the files below always works.': 'Aşağıdaki dosyalara Ctrl ile tıklamak her zaman çalışır.',
  // Statistics
  'Statistics': 'İstatistikler',
  'Changes apply right away. Everything stays on this computer.': 'Değişiklikler hemen uygulanır. Her şey bu bilgisayarda kalır.',
  'All-time total (Recommended)': 'Tüm zamanların toplamı (Önerilir)',
  'Adds up the size of every file you delete and shows it in the left column. While this is off, nothing is added. Your total so far is kept.': 'Sildiğin her dosyanın boyutunu toplar ve sol sütunda gösterir. Kapalıyken hiçbir şey eklenmez. Şimdiye kadarki toplamın saklanır.',
  // Recycle Bin
  'Empty Recycle Bin': 'Kutuyu boşalt',
  'Recycle Bin is empty': 'Kutu boş',
  'Emptying...': 'Boşaltılıyor...',
  '{n} item, {size}': '{n} öğe, {size}',
  '{n} items, {size}': '{n} öğe, {size}',
  'Empty the Recycle Bin?': 'Geri Dönüşüm Kutusu boşaltılsın mı?',
  '{n} item, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} öğe, {size}, kalıcı olarak silinecek. Buna kutudaki her şey dahil, Tinderust dışında sildiklerin de. Bu işlem geri alınamaz.',
  '{n} items, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} öğe, {size}, kalıcı olarak silinecek. Buna kutudaki her şey dahil, Tinderust dışında sildiklerin de. Bu işlem geri alınamaz.',
  '{n} item is still in the Recycle Bin. Another program may be using it.': '{n} öğe hâlâ Geri Dönüşüm Kutusunda. Başka bir program kullanıyor olabilir.',
  '{n} items are still in the Recycle Bin. Another program may be using them.': '{n} öğe hâlâ Geri Dönüşüm Kutusunda. Başka bir program kullanıyor olabilir.',
  'Recycle Bin emptied, {size} freed.': 'Geri Dönüşüm Kutusu boşaltıldı, {size} yer açıldı.',
  'The files you deleted are no longer in the Recycle Bin.': 'Sildiğin dosyalar artık Geri Dönüşüm Kutusunda değil.',
  'Windows did not empty the Recycle Bin.': 'Windows Geri Dönüşüm Kutusunu boşaltmadı.',
  // Updates
  'What\'s new': 'Yenilikler', 'Update now': 'Şimdi güncelle', 'Update later': 'Sonra', 'Update available': 'Güncelleme var', 'Downloading': 'İndiriliyor', 'Restarting': 'Yeniden açılıyor', 'Update failed': 'Güncellenemedi', 'Try again': 'Yeniden dene', 'Download': 'İndir',
  'Checking': 'Denetleniyor', 'Check for updates': 'Güncellemeleri denetle', 'You have the latest version': 'En son sürüm sende', 'Version {version} is ready.': 'Sürüm {version} hazır.', 'Version {version}. You can keep going.': 'Sürüm {version}. Devam edebilirsin.',
  'You will be back in a moment.': 'Birazdan döneceksin.', 'You can download it from the website instead.': 'Bunun yerine web sitesinden indirebilirsin.', 'Updated to version {version}.': 'Sürüm {version} yüklendi.',
  // Warnings
  'Open {name}?': '{name} açılsın mı?', 'Open anyway': 'Yine de aç', 'Deleted files go to the Recycle Bin, so you can still put them back.': 'Silinen dosyalar Geri Dönüşüm Kutusuna gider. Onları yine geri koyabilirsin.',
  'This folder is part of AppData, where apps keep their settings and data. Deleting files here can reset or break an app.': 'Bu klasör, uygulamaların ayarlarını ve verilerini sakladığı AppData\'nın içinde. Burada dosya silmek bir uygulamayı sıfırlayabilir veya bozabilir.',
  'This is your whole user folder. Some programs keep their settings directly in it.': 'Bu, kullanıcı klasörünün tamamı. Bazı programlar ayarlarını doğrudan burada saklar.',
  'Folders starting with a dot hold settings and keys. Deleting files here can break a program or lock you out of an account.': 'Noktayla başlayan klasörlerde ayarlar ve anahtarlar bulunur. Burada dosya silmek bir programı bozabilir veya bir hesaba girişini engelleyebilir.',
  '{path} looks like a code project. Deleting single files can break it.': '{path} bir kod projesine benziyor. Tek tek dosya silmek onu bozabilir.',
  // Messages from the program
  'This list is out of date. Open the folder again.': 'Bu liste güncel değil. Klasörü yeniden aç.', 'That folder cannot be opened.': 'Bu klasör açılamıyor.', 'The folder has moved. Open it again.': 'Klasör taşınmış. Yeniden aç.', 'That file is already being handled.': 'Bu dosya zaten işleniyor.',
  'It is no longer in the folder.': 'Artık klasörde değil.', 'It is no longer a regular file.': 'Artık normal bir dosya değil.', 'It changed since you opened the folder.': 'Klasörü açtığından beri değişmiş.', 'It cannot be put back from here. Check the Recycle Bin.': 'Buradan geri konamıyor. Geri Dönüşüm Kutusuna bak.',
  'The copy you chose to keep has changed or is gone.': 'Tutmayı seçtiğin kopya değişmiş veya artık yok.', 'The list of kept files could not be saved.': 'Tutulan dosyaların listesi kaydedilemedi.', 'The folder window did not open. {why}': 'Klasör penceresi açılmadı. {why}',
  'It cannot be read.': 'Okunamıyor.', 'Too large to load at once.': 'Tek seferde açılamayacak kadar büyük.',
  'Network folders are off limits. Files deleted there skip the Recycle Bin.': 'Ağ klasörleri kapalı. Orada silinen dosyalar Geri Dönüşüm Kutusuna gitmez.', 'No folder was chosen.': 'Klasör seçilmedi.', 'Use a full path, such as C:\\Users\\you\\Downloads.': 'Tam yol kullan, örneğin C:\\Users\\sen\\Downloads.',
  'That folder does not exist or cannot be opened.': 'Bu klasör yok veya açılamıyor.', 'That is a file. Choose the folder it is in.': 'Bu bir dosya. İçinde bulunduğu klasörü seç.', 'That is a whole drive. Choose a folder inside it.': 'Bu bütün bir sürücü. İçinden bir klasör seç.',
  'Only internal drives are allowed. Files deleted from other drives may skip the Recycle Bin.': 'Yalnızca dahili sürücüler kullanılabilir. Diğer sürücülerden silinen dosyalar Geri Dönüşüm Kutusuna gitmeyebilir.', 'Windows needs that folder.': 'Windows bu klasöre ihtiyaç duyuyor.',
  'Windows or your apps need {path}. Nothing in it can be deleted here.': 'Windows veya uygulamaların şuna ihtiyacı var: {path}. İçindeki hiçbir şey burada silinemez.', 'That holds every user account on this PC.': 'Bu klasörde bilgisayardaki tüm kullanıcı hesapları var.', 'That belongs to another user account.': 'Bu, başka bir kullanıcı hesabına ait.', 'That is this app\'s own folder.': 'Bu, uygulamanın kendi klasörü.',
  'It does not fit in the Recycle Bin, or the bin is turned off.': 'Geri Dönüşüm Kutusuna sığmıyor veya kutu kapalı.', 'Another program is using it.': 'Başka bir program kullanıyor.', 'Windows denied access to it.': 'Windows erişime izin vermedi.', 'Windows did not delete it.': 'Windows silmedi.',
  'It is no longer in the Recycle Bin.': 'Artık Geri Dönüşüm Kutusunda değil.', 'Another file now has that name. Restore it from the Recycle Bin.': 'Artık aynı adda başka bir dosya var. Geri Dönüşüm Kutusundan geri yükle.',
  'The address is not secure.': 'Adres güvenli değil.', 'GitHub could not be reached. Check your internet connection.': 'GitHub\'a ulaşılamadı. İnternet bağlantını denetle.', 'GitHub answered with error {status}. Try again later.': 'GitHub {status} hatası verdi. Daha sonra yeniden dene.', 'The download is larger than expected.': 'İndirilen dosya beklenenden büyük.',
  'GitHub sent an answer that could not be read.': 'GitHub\'ın yanıtı okunamadı.', 'Check for updates first.': 'Önce güncellemeleri denetle.', 'The download was damaged, so it was not installed.': 'İndirilen dosya bozuktu, bu yüzden yüklenmedi.', 'Download the update first.': 'Önce güncellemeyi indir.', 'This folder does not allow changes.': 'Bu klasör değişikliğe izin vermiyor.',
  'The new version could not start, so nothing was changed. {why}': 'Yeni sürüm başlatılamadı, bu yüzden hiçbir şey değişmedi. {why}',
  // Install and remove window
  'Remove Tinderust?': 'Tinderust kaldırılsın mı?', 'Your files stay where they are, and so does your Recycle Bin.': 'Dosyaların ve Geri Dönüşüm Kutun olduğu gibi kalır.', 'Also remove my settings': 'Ayarlarımı da kaldır', 'Remove': 'Kaldır', 'Removing': 'Kaldırılıyor',
  'Update to Tinderust {version}': 'Tinderust {version} sürümüne güncelle', 'Install Tinderust {version}': 'Tinderust {version} kur', 'Your folders and settings are kept.': 'Klasörlerin ve ayarların korunur.', 'Only for you, so Windows does not ask for a password.': 'Yalnızca senin için kurulur, bu yüzden Windows parola sormaz.',
  'Desktop shortcut': 'Masaüstü kısayolu', 'Update': 'Güncelle', 'Install': 'Kur', 'Installing': 'Kuruluyor', 'Tinderust was removed': 'Tinderust kaldırıldı', 'You can close this window.': 'Bu pencereyi kapatabilirsin.',
  'Windows did not say where apps go.': 'Windows uygulamaların yerini bildirmedi.', 'The setup file could not be read. {why}': 'Kurulum dosyası okunamadı. {why}', 'The program could not be copied. {why}': 'Program kopyalanamadı. {why}', 'There is no Start menu folder.': 'Başlat menüsü klasörü yok.',
  'The Start menu shortcut could not be made. {why}': 'Başlat menüsü kısayolu oluşturulamadı. {why}', 'Tinderust could not start. {why}': 'Tinderust başlatılamadı. {why}', 'This copy of Tinderust was not installed. Delete its file to remove it.': 'Tinderust\'ın bu kopyası kurulmamış. Kaldırmak için dosyasını sil.',
  // Mac and Linux
  'Only folders inside your own user folder can be opened.': 'Yalnızca kendi kullanıcı klasörünün içindeki klasörler açılabilir.',
  'Only folders on the same drive as your user folder can be opened. Files deleted from other drives may skip the Recycle Bin.': 'Yalnızca kullanıcı klasörünle aynı sürücüdeki klasörler açılabilir. Diğer sürücülerden silinen dosyalar Geri Dönüşüm Kutusuna gitmeyebilir.',
  'That is the inside of an app or a library. Deleting single files there can break it.': 'Burası bir uygulamanın veya arşivin içi. Orada tek tek dosya silmek onu bozabilir.',
  'Use a full path, such as /home/you/Downloads.': 'Tam yol kullan, örneğin /home/sen/Downloads.',
  'Everything in the bin will be deleted for good, also what you deleted outside Tinderust. You cannot undo this.': 'Kutudaki her şey kalıcı olarak silinecek. Tinderust dışında sildiklerin de buna dahil. Bu geri alınamaz.',
  'Recycle Bin emptied.': 'Geri Dönüşüm Kutusu boşaltıldı.',
  'macOS did not let Tinderust empty the Trash. Allow it in System Settings, Privacy & Security, Automation, or empty it in Finder.': 'macOS, Tinderust\'ın Çöp Sepeti\'ni boşaltmasına izin vermedi. Sistem Ayarları, Gizlilik ve Güvenlik, Otomasyon bölümünden izin ver veya Finder\'da boşalt.',
  'Version {version} is ready on the website.': '{version} sürümü web sitesinde hazır.',
}, fr: {
  // Left column
  'Folders': 'Dossiers', 'Added by you': 'Ajoutés par vous', 'Choose a folder': 'Choisir un dossier', 'Practice': 'Entraînement', 'Demo files': 'Fichiers de démo',
  'Downloads': 'Téléchargements', 'Pictures': 'Images', 'Videos': 'Vidéos', 'Music': 'Musique', 'Desktop': 'Bureau', 'Documents': 'Documents',
  'Remove from this list. Files stay where they are.': 'Retirer de cette liste. Les fichiers restent où ils sont.', 'Remove {name} from this list': 'Retirer {name} de cette liste', 'Use + to add a folder.': 'Utilisez + pour ajouter un dossier.',
  'This session': 'Cette session', 'Moved to Recycle Bin': 'Mis à la corbeille', '{n} deleted': 'Supprimés : {n}', '{n} kept': 'Gardés : {n}', '{size} in total': '{size} au total',
  '{n} file moved to the Recycle Bin since you started': '{n} fichier mis à la corbeille depuis l’ouverture', '{n} files moved to the Recycle Bin since you started': '{n} fichiers mis à la corbeille depuis l’ouverture',
  'Settings': 'Paramètres', 'Settings (Ctrl+,)': 'Paramètres (Ctrl+,)',
  // Toolbar
  'Choose folder': 'Choisir un dossier', 'Undo': 'Annuler', 'Undo (Ctrl+Z)': 'Annuler (Ctrl+Z)', 'Show in folder': 'Afficher dans le dossier', 'Review deleted files': 'Voir les fichiers supprimés',
  'Show first': 'Afficher d’abord', 'Newest files': 'Plus récents', 'Oldest files': 'Plus anciens', 'Biggest files': 'Plus gros', 'Minimize': 'Réduire', 'Maximize': 'Agrandir', 'Close': 'Fermer',
  // Files
  'Pick a folder to clean out': 'Choisissez un dossier à trier',
  'Folders are on the left. Swipe left to delete a file, right to keep it. Deleted files go to the Recycle Bin.': 'Les dossiers sont à gauche. Glissez vers la gauche pour supprimer un fichier, vers la droite pour le garder. Les fichiers supprimés vont dans la corbeille.',
  'File types': 'Types de fichiers', 'All': 'Tous', 'Photos': 'Photos', 'Sounds': 'Sons', 'Other': 'Autres',
  'Delete': 'Supprimer', 'Keep': 'Garder', '{n} bytes': '{n} octets', '{n} file': '{n} fichier', '{n} files': '{n} fichiers', '{type} file': 'Fichier {type}', 'No file type': 'Sans type',
  '{n} file left, {size}': '{n} fichier restant, {size}', '{n} files left, {size}': '{n} fichiers restants, {size}', 'Show {n} kept before': 'Afficher les fichiers déjà gardés ({n})',
  'Size of the strip below': 'Taille de la bande du bas', 'Drag to resize. Double-click to reset.': 'Glissez pour redimensionner. Double-cliquez pour rétablir.', 'Files left, in order': 'Fichiers restants, dans l’ordre',
  '{n} file left out: hidden, system, linked or online-only.': '{n} fichier ignoré : caché, système, lié ou seulement en ligne.', '{n} files left out: hidden, system, linked or online-only.': '{n} fichiers ignorés : cachés, système, liés ou seulement en ligne.',
  'Nothing left of this type. Showing all files.': 'Plus aucun fichier de ce type. Tous les fichiers sont affichés.',
  '{name} was not deleted. {why}': '{name} n’a pas été supprimé. {why}', '{n} file was not deleted. {why}': '{n} fichier n’a pas été supprimé. {why}', '{n} files were not deleted. {why}': '{n} fichiers n’ont pas été supprimés. {why}',
  '{name} was not put back. {why}': '{name} n’a pas été remis en place. {why}', '{n} file was not put back. {why}': '{n} fichier n’a pas été remis en place. {why}', '{n} files were not put back. {why}': '{n} fichiers n’ont pas été remis en place. {why}',
  // Search, filters, selecting
  'Search names': 'Rechercher un nom', 'Search names (Ctrl+F)': 'Rechercher un nom (Ctrl+F)', 'Clear the search': 'Effacer la recherche', 'Quick filters': 'Filtres rapides',
  'Older than 6 months': 'Plus de 6 mois', 'Not changed in the last 6 months': 'Pas modifiés depuis 6 mois', 'Over 100 MB': 'Plus de 100 Mo', 'Files larger than 100 MB': 'Fichiers de plus de 100 Mo', 'Old installers': 'Vieux installateurs', 'Setup files older than 30 days': 'Fichiers d’installation de plus de 30 jours',
  'No files match': 'Aucun fichier trouvé', '{n} file is hidden by your search or filters.': '{n} fichier est masqué par votre recherche ou vos filtres.', '{n} files are hidden by your search or filters.': '{n} fichiers sont masqués par votre recherche ou vos filtres.', 'Show all files': 'Afficher tous les fichiers',
  'Select': 'Sélectionner', 'Selected files': 'Fichiers sélectionnés', '{n} selected, {size}': 'Sélection : {n}, {size}', 'Click files below to select them': 'Cliquez sur les fichiers ci-dessous pour les sélectionner', 'Select all': 'Tout sélectionner', 'Select none': 'Tout désélectionner', 'Cancel': 'Annuler',
  'Delete {n} file?': 'Supprimer {n} fichier ?', 'Delete {n} files?': 'Supprimer {n} fichiers ?', '{size} in total.': '{size} au total.',
  // Duplicates
  'Find duplicates': 'Chercher les doublons', 'Duplicates': 'Doublons', 'Comparing files': 'Comparaison des fichiers', 'No duplicates in this folder.': 'Aucun doublon dans ce dossier.', 'Back to the files': 'Retour aux fichiers',
  'Identical files side by side. Click one to change what happens to it.': 'Fichiers identiques côte à côte. Cliquez sur un fichier pour changer son sort.', '{n} identical files, {size} each': '{n} fichiers identiques de {size}',
  'Delete {n} file, {size}': 'Supprimer {n} fichier, {size}', 'Delete {n} files, {size}': 'Supprimer {n} fichiers, {size}', 'One copy always stays. Choose another one to keep first.': 'Une copie reste toujours. Choisissez d’abord une autre copie à garder.',
  // Previews
  'No preview for this file.': 'Pas d’aperçu pour ce fichier.', 'No preview for this type.': 'Pas d’aperçu pour ce type.', 'This file is empty.': 'Ce fichier est vide.', 'Opening the file': 'Ouverture du fichier',
  'Previews are off for this type. Turn them on in Settings.': 'Les aperçus sont désactivés pour ce type. Activez-les dans les paramètres.', 'No preview. The file may be damaged or locked with a password.': 'Pas d’aperçu. Le fichier est peut-être endommagé ou protégé par un mot de passe.',
  'This video type cannot be played here.': 'Ce type de vidéo ne peut pas être lu ici.', 'This sound type cannot be played here.': 'Ce type de son ne peut pas être lu ici.', 'Press Play to listen.': 'Appuyez sur Lecture pour écouter.',
  'Play or pause (Space)': 'Lecture ou pause (Espace)', 'Play': 'Lecture', 'Pause': 'Pause', 'Up and Down arrow keys skip 5 seconds': 'Les flèches haut et bas avancent ou reculent de 5 secondes', 'Sound (M)': 'Son (M)', 'Volume': 'Volume', 'Mute': 'Couper le son', 'Unmute': 'Rétablir le son', 'Muted': 'Son coupé',
  'This is the start of a longer document.': 'Ceci est le début d’un document plus long.', 'Chart or diagram': 'Graphique ou diagramme', 'Showing the first {n} of {all} slides.': 'Affichage des {n} premières diapositives sur {all}.', 'This sheet is empty.': 'Cette feuille est vide.',
  'Showing the first {n} rows.': 'Affichage des {n} premières lignes.', 'Showing the first {n} of {all} sheets.': 'Affichage des {n} premières feuilles sur {all}.', 'This is the start of the book.': 'Ceci est le début du livre.', 'Showing the first {n} files.': 'Affichage des {n} premiers fichiers.', 'A password is needed to unpack this.': 'Un mot de passe est nécessaire pour extraire ceci.',
  '{n} file inside, {size} when unpacked': '{n} fichier à l’intérieur, {size} une fois extrait', '{n} files inside, {size} when unpacked': '{n} fichiers à l’intérieur, {size} une fois extraits',
  // Deleted files
  '{name}: all sorted': '{name} : tout est trié', 'Deleted files': 'Fichiers supprimés', 'Put back': 'Remettre', 'Put back {name}': 'Remettre {name}', '{size}, from {folder}': '{size}, de {folder}',
  '{n} file in the Recycle Bin, {size}. Empty the bin to free up the space.': '{n} fichier dans la corbeille, {size}. Videz la corbeille pour libérer l’espace.', '{n} files in the Recycle Bin, {size}. Empty the bin to free up the space.': '{n} fichiers dans la corbeille, {size}. Videz la corbeille pour libérer l’espace.',
  'No files here. Files inside its subfolders are not shown.': 'Aucun fichier ici. Les fichiers des sous-dossiers ne sont pas affichés.', 'You have already decided on every file here.': 'Vous avez déjà trié tous les fichiers ici.', 'Nothing was deleted.': 'Rien n’a été supprimé.',
  // Settings
  'Close settings': 'Fermer les paramètres', 'Appearance': 'Apparence', 'Preferences': 'Préférences', 'Keyboard': 'Clavier', 'About': 'À propos', 'Changes apply right away.': 'Les changements s’appliquent tout de suite.',
  'Theme': 'Thème', 'Accent color': 'Couleur d’accent', 'Light': 'Clair', 'Dark': 'Sombre', 'Same as Windows': 'Comme Windows', 'Violet': 'Violet', 'Blue': 'Bleu', 'Cyan': 'Cyan', 'Amber': 'Ambre', 'Graphite': 'Graphite', 'Custom': 'Autre', 'Choose a color': 'Choisir une couleur', 'Choose a custom accent color': 'Choisir une couleur d’accent personnalisée',
  'Practice mode': 'Mode entraînement', 'Shows Demo files in the left column, for trying the app without touching your own files.': 'Affiche des fichiers de démo dans la colonne de gauche, pour essayer l’application sans toucher à vos fichiers.',
  'Look for updates': 'Rechercher les mises à jour', 'Asks GitHub for a newer version when the app opens. Nothing about you or your files is sent.': 'Demande à GitHub s’il existe une version plus récente à l’ouverture. Rien sur vous ni sur vos fichiers n’est envoyé.',
  'Remember kept files': 'Se souvenir des fichiers gardés', 'Files you keep stay hidden the next time you open the folder. A file that changed comes up again.': 'Les fichiers gardés restent masqués à la prochaine ouverture du dossier. Un fichier modifié réapparaît.', 'Language': 'Langue',
  'File previews': 'Aperçus des fichiers', 'All file previews': 'Tous les aperçus de fichiers', 'Shows what is inside a file. Types that are off show only their icon.': 'Montre le contenu d’un fichier. Les types désactivés n’affichent que leur icône.',
  'Excel and tables': 'Excel et tableaux', 'Text and code': 'Texte et code', 'txt, json, html, and other files with plain text': 'txt, json, html et autres fichiers en texte brut', 'E-books': 'Livres numériques', 'Archives': 'Archives', 'Fonts': 'Polices',
  'These work while a file is on screen.': 'Ces touches fonctionnent quand un fichier est à l’écran.', 'Select several files below': 'Sélectionner plusieurs fichiers en bas', 'Click': 'Clic', 'Space': 'Espace', 'Play or pause': 'Lecture ou pause', 'Skip 5 seconds, or scroll a document': 'Sauter 5 secondes, ou faire défiler un document', 'Sound on or off': 'Activer ou couper le son', 'Open settings': 'Ouvrir les paramètres',
  'Opens in your browser': 'S’ouvre dans votre navigateur',
  'More to come...': 'D’autres à venir...',
  'Other apps': 'Autres applications', 'More from Mei. Free and open source.': 'D’autres créations de Mei. Gratuites et open source.', 'The Windows services app, rebuilt: fast, clear, and with search. Start, stop, undo changes and save snapshots.': 'L’application des services Windows, refaite : rapide, claire et avec une recherche. Démarrez, arrêtez, annulez des changements et enregistrez des instantanés.', 'View on GitHub': 'Voir sur GitHub',
  'Top bar': 'Barre du haut', 'Choose what is shown above your files. This hides only buttons, never files.': 'Choisissez ce qui s’affiche au-dessus de vos fichiers. Seuls les boutons sont masqués, jamais les fichiers.', 'Search and filters': 'Recherche et filtres', 'Tools': 'Outils', 'When this is off, click a type again to see all files.': 'Si ce bouton est désactivé, cliquez à nouveau sur un type pour revoir tous les fichiers.', 'When this is off, Ctrl+F is off too.': 'Si la recherche est désactivée, Ctrl+F l’est aussi.', 'Ctrl+click on the files below always works.': 'Ctrl+clic sur les fichiers en bas fonctionne dans tous les cas.',
  // Statistics
  'Statistics': 'Statistiques',
  'Changes apply right away. Everything stays on this computer.': 'Les changements s’appliquent aussitôt. Tout reste sur cet ordinateur.',
  'All-time total (Recommended)': 'Total général (Recommandé)',
  'Adds up the size of every file you delete and shows it in the left column. While this is off, nothing is added. Your total so far is kept.': 'Additionne la taille de chaque fichier supprimé et l’affiche dans la colonne de gauche. Si cette option est désactivée, rien n’est ajouté. Votre total actuel est conservé.',
  // Recycle Bin
  'Empty Recycle Bin': 'Vider la corbeille',
  'Recycle Bin is empty': 'La corbeille est vide',
  'Emptying...': 'Vidage...',
  '{n} item, {size}': '{n} élément, {size}',
  '{n} items, {size}': '{n} éléments, {size}',
  'Empty the Recycle Bin?': 'Vider la corbeille ?',
  '{n} item, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} élément, {size}, sera supprimé définitivement. Cela concerne tout le contenu de la corbeille, même ce que vous avez supprimé hors de Tinderust. Cette action est irréversible.',
  '{n} items, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} éléments, {size}, seront supprimés définitivement. Cela concerne tout le contenu de la corbeille, même ce que vous avez supprimé hors de Tinderust. Cette action est irréversible.',
  '{n} item is still in the Recycle Bin. Another program may be using it.': '{n} élément est encore dans la corbeille. Un autre programme l’utilise peut-être.',
  '{n} items are still in the Recycle Bin. Another program may be using them.': '{n} éléments sont encore dans la corbeille. Un autre programme les utilise peut-être.',
  'Recycle Bin emptied, {size} freed.': 'Corbeille vidée, {size} libérés.',
  'The files you deleted are no longer in the Recycle Bin.': 'Les fichiers que vous avez supprimés ne sont plus dans la corbeille.',
  'Windows did not empty the Recycle Bin.': 'Windows n’a pas vidé la corbeille.',
  // Updates
  'What\'s new': 'Nouveautés', 'Update now': 'Mettre à jour', 'Update later': 'Plus tard', 'Update available': 'Mise à jour', 'Downloading': 'Téléchargement', 'Restarting': 'Redémarrage', 'Update failed': 'Échec de la mise à jour', 'Try again': 'Réessayer', 'Download': 'Télécharger',
  'Checking': 'Vérification', 'Check for updates': 'Rechercher des mises à jour', 'You have the latest version': 'Vous avez la dernière version', 'Version {version} is ready.': 'La version {version} est prête.', 'Version {version}. You can keep going.': 'Version {version}. Vous pouvez continuer.',
  'You will be back in a moment.': 'Vous serez de retour dans un instant.', 'You can download it from the website instead.': 'Vous pouvez la télécharger depuis le site web à la place.', 'Updated to version {version}.': 'Mis à jour vers la version {version}.',
  // Warnings
  'Open {name}?': 'Ouvrir {name} ?', 'Open anyway': 'Ouvrir quand même', 'Deleted files go to the Recycle Bin, so you can still put them back.': 'Les fichiers supprimés vont dans la corbeille, vous pouvez donc encore les remettre en place.',
  'This folder is part of AppData, where apps keep their settings and data. Deleting files here can reset or break an app.': 'Ce dossier fait partie d’AppData, où les applications gardent leurs réglages et leurs données. Supprimer des fichiers ici peut réinitialiser ou casser une application.',
  'This is your whole user folder. Some programs keep their settings directly in it.': 'C’est votre dossier utilisateur entier. Certains programmes y gardent directement leurs réglages.',
  'Folders starting with a dot hold settings and keys. Deleting files here can break a program or lock you out of an account.': 'Les dossiers dont le nom commence par un point contiennent des réglages et des clés. Supprimer des fichiers ici peut casser un programme ou vous bloquer l’accès à un compte.',
  '{path} looks like a code project. Deleting single files can break it.': '{path} ressemble à un projet de code. Supprimer des fichiers isolés peut le casser.',
  // Messages from the program
  'This list is out of date. Open the folder again.': 'Cette liste n’est plus à jour. Ouvrez à nouveau le dossier.', 'That folder cannot be opened.': 'Ce dossier ne peut pas être ouvert.', 'The folder has moved. Open it again.': 'Le dossier a été déplacé. Ouvrez-le à nouveau.', 'That file is already being handled.': 'Ce fichier est déjà en cours de traitement.',
  'It is no longer in the folder.': 'Il n’est plus dans le dossier.', 'It is no longer a regular file.': 'Ce n’est plus un fichier ordinaire.', 'It changed since you opened the folder.': 'Il a changé depuis l’ouverture du dossier.', 'It cannot be put back from here. Check the Recycle Bin.': 'Il ne peut pas être remis en place d’ici. Regardez dans la corbeille.',
  'The copy you chose to keep has changed or is gone.': 'La copie que vous vouliez garder a changé ou n’existe plus.', 'The list of kept files could not be saved.': 'La liste des fichiers gardés n’a pas pu être enregistrée.', 'The folder window did not open. {why}': 'La fenêtre de choix du dossier ne s’est pas ouverte. {why}',
  'It cannot be read.': 'Lecture impossible.', 'Too large to load at once.': 'Trop volumineux pour être chargé en une fois.',
  'Network folders are off limits. Files deleted there skip the Recycle Bin.': 'Les dossiers réseau sont exclus. Les fichiers supprimés là-bas ne passent pas par la corbeille.', 'No folder was chosen.': 'Aucun dossier n’a été choisi.', 'Use a full path, such as C:\\Users\\you\\Downloads.': 'Utilisez un chemin complet, comme C:\\Users\\vous\\Downloads.',
  'That folder does not exist or cannot be opened.': 'Ce dossier n’existe pas ou ne peut pas être ouvert.', 'That is a file. Choose the folder it is in.': 'C’est un fichier. Choisissez le dossier qui le contient.', 'That is a whole drive. Choose a folder inside it.': 'C’est un disque entier. Choisissez un dossier à l’intérieur.',
  'Only internal drives are allowed. Files deleted from other drives may skip the Recycle Bin.': 'Seuls les disques internes sont autorisés. Les fichiers supprimés d’autres disques peuvent ne pas passer par la corbeille.', 'Windows needs that folder.': 'Windows a besoin de ce dossier.',
  'Windows or your apps need {path}. Nothing in it can be deleted here.': 'Windows ou vos applications ont besoin de {path}. Rien de ce qu’il contient ne peut être supprimé ici.', 'That holds every user account on this PC.': 'Ce dossier contient tous les comptes utilisateur de ce PC.', 'That belongs to another user account.': 'Ce dossier appartient à un autre compte utilisateur.', 'That is this app\'s own folder.': 'C’est le dossier de cette application.',
  'It does not fit in the Recycle Bin, or the bin is turned off.': 'Il ne tient pas dans la corbeille, ou la corbeille est désactivée.', 'Another program is using it.': 'Un autre programme l’utilise.', 'Windows denied access to it.': 'Windows en a refusé l’accès.', 'Windows did not delete it.': 'Windows ne l’a pas supprimé.',
  'It is no longer in the Recycle Bin.': 'Il n’est plus dans la corbeille.', 'Another file now has that name. Restore it from the Recycle Bin.': 'Un autre fichier porte maintenant ce nom. Restaurez-le depuis la corbeille.',
  'The address is not secure.': 'L’adresse n’est pas sécurisée.', 'GitHub could not be reached. Check your internet connection.': 'GitHub est injoignable. Vérifiez votre connexion internet.', 'GitHub answered with error {status}. Try again later.': 'GitHub a répondu avec l’erreur {status}. Réessayez plus tard.', 'The download is larger than expected.': 'Le téléchargement est plus volumineux que prévu.',
  'GitHub sent an answer that could not be read.': 'La réponse de GitHub n’a pas pu être lue.', 'Check for updates first.': 'Recherchez d’abord des mises à jour.', 'The download was damaged, so it was not installed.': 'Le téléchargement était endommagé, il n’a donc pas été installé.', 'Download the update first.': 'Téléchargez d’abord la mise à jour.', 'This folder does not allow changes.': 'Ce dossier n’autorise pas les modifications.',
  'The new version could not start, so nothing was changed. {why}': 'La nouvelle version n’a pas pu démarrer, rien n’a donc été changé. {why}',
  // Install and remove window
  'Remove Tinderust?': 'Supprimer Tinderust ?', 'Your files stay where they are, and so does your Recycle Bin.': 'Vos fichiers restent où ils sont, et votre corbeille aussi.', 'Also remove my settings': 'Supprimer aussi mes réglages', 'Remove': 'Supprimer', 'Removing': 'Suppression',
  'Update to Tinderust {version}': 'Mettre à jour vers Tinderust {version}', 'Install Tinderust {version}': 'Installer Tinderust {version}', 'Your folders and settings are kept.': 'Vos dossiers et vos réglages sont conservés.', 'Only for you, so Windows does not ask for a password.': 'Seulement pour vous, Windows ne demande donc pas de mot de passe.',
  'Desktop shortcut': 'Raccourci sur le bureau', 'Update': 'Mettre à jour', 'Install': 'Installer', 'Installing': 'Installation', 'Tinderust was removed': 'Tinderust a été supprimé', 'You can close this window.': 'Vous pouvez fermer cette fenêtre.',
  'Windows did not say where apps go.': 'Windows n’a pas indiqué où vont les applications.', 'The setup file could not be read. {why}': 'Le fichier d’installation n’a pas pu être lu. {why}', 'The program could not be copied. {why}': 'Le programme n’a pas pu être copié. {why}', 'There is no Start menu folder.': 'Le dossier du menu Démarrer est introuvable.',
  'The Start menu shortcut could not be made. {why}': 'Le raccourci du menu Démarrer n’a pas pu être créé. {why}', 'Tinderust could not start. {why}': 'Tinderust n’a pas pu démarrer. {why}', 'This copy of Tinderust was not installed. Delete its file to remove it.': 'Cette copie de Tinderust n’a pas été installée. Supprimez son fichier pour l’enlever.',
  // Sizes
  'KB': 'Ko', 'MB': 'Mo', 'GB': 'Go', 'TB': 'To',
  // Mac and Linux
  'Only folders inside your own user folder can be opened.': 'Seuls les dossiers situés dans votre dossier personnel peuvent être ouverts.',
  'Only folders on the same drive as your user folder can be opened. Files deleted from other drives may skip the Recycle Bin.': 'Seuls les dossiers du même disque que votre dossier personnel peuvent être ouverts. Les fichiers supprimés d’autres disques peuvent ne pas passer par la corbeille.',
  'That is the inside of an app or a library. Deleting single files there can break it.': 'C’est l’intérieur d’une application ou d’une photothèque. Y supprimer des fichiers peut l’abîmer.',
  'Use a full path, such as /home/you/Downloads.': 'Utilisez un chemin complet, par exemple /home/vous/Downloads.',
  'Everything in the bin will be deleted for good, also what you deleted outside Tinderust. You cannot undo this.': 'Tout le contenu de la corbeille sera supprimé définitivement, y compris ce que vous avez supprimé hors de Tinderust. C’est irréversible.',
  'Recycle Bin emptied.': 'Corbeille vidée.',
  'macOS did not let Tinderust empty the Trash. Allow it in System Settings, Privacy & Security, Automation, or empty it in Finder.': 'macOS n’a pas laissé Tinderust vider la corbeille. Autorisez-le dans Réglages Système, Confidentialité et sécurité, Automatisation, ou videz-la dans le Finder.',
  'Version {version} is ready on the website.': 'La version {version} est disponible sur le site.',
}, es: {
  // Left column
  'Folders': 'Carpetas', 'Added by you': 'Añadidas por ti', 'Choose a folder': 'Elegir una carpeta', 'Practice': 'Práctica', 'Demo files': 'Archivos de prueba',
  'Downloads': 'Descargas', 'Pictures': 'Imágenes', 'Videos': 'Vídeos', 'Music': 'Música', 'Desktop': 'Escritorio', 'Documents': 'Documentos',
  'Remove from this list. Files stay where they are.': 'Quitar de esta lista. Los archivos se quedan donde están.', 'Remove {name} from this list': 'Quitar {name} de esta lista', 'Use + to add a folder.': 'Usa + para añadir una carpeta.',
  'This session': 'Esta sesión', 'Moved to Recycle Bin': 'En la papelera', '{n} deleted': 'Borrados: {n}', '{n} kept': 'Guardados: {n}', '{size} in total': '{size} en total',
  '{n} file moved to the Recycle Bin since you started': '{n} archivo enviado a la papelera desde que empezaste', '{n} files moved to the Recycle Bin since you started': '{n} archivos enviados a la papelera desde que empezaste',
  'Settings': 'Ajustes', 'Settings (Ctrl+,)': 'Ajustes (Ctrl+,)',
  // Toolbar
  'Choose folder': 'Elegir carpeta', 'Undo': 'Deshacer', 'Undo (Ctrl+Z)': 'Deshacer (Ctrl+Z)', 'Show in folder': 'Mostrar en la carpeta', 'Review deleted files': 'Ver los archivos borrados',
  'Show first': 'Mostrar primero', 'Newest files': 'Más recientes', 'Oldest files': 'Más antiguos', 'Biggest files': 'Más grandes', 'Minimize': 'Minimizar', 'Maximize': 'Maximizar', 'Close': 'Cerrar',
  // Files
  'Pick a folder to clean out': 'Elige una carpeta para limpiar',
  'Folders are on the left. Swipe left to delete a file, right to keep it. Deleted files go to the Recycle Bin.': 'Las carpetas están a la izquierda. Desliza a la izquierda para borrar un archivo y a la derecha para guardarlo. Los archivos borrados van a la papelera.',
  'File types': 'Tipos de archivo', 'All': 'Todos', 'Photos': 'Fotos', 'Sounds': 'Sonidos', 'Other': 'Otros',
  'Delete': 'Borrar', 'Keep': 'Guardar', '{n} bytes': '{n} bytes', '{n} file': '{n} archivo', '{n} files': '{n} archivos', '{type} file': 'Archivo {type}', 'No file type': 'Sin tipo',
  '{n} file left, {size}': 'Queda {n} archivo, {size}', '{n} files left, {size}': 'Quedan {n} archivos, {size}', 'Show {n} kept before': 'Mostrar los ya guardados ({n})',
  'Size of the strip below': 'Tamaño de la tira inferior', 'Drag to resize. Double-click to reset.': 'Arrastra para cambiar el tamaño. Haz doble clic para restablecerlo.', 'Files left, in order': 'Archivos restantes, en orden',
  '{n} file left out: hidden, system, linked or online-only.': '{n} archivo omitido: oculto, del sistema, enlazado o solo en línea.', '{n} files left out: hidden, system, linked or online-only.': '{n} archivos omitidos: ocultos, del sistema, enlazados o solo en línea.',
  'Nothing left of this type. Showing all files.': 'No queda nada de este tipo. Se muestran todos los archivos.',
  '{name} was not deleted. {why}': '{name} no se ha borrado. {why}', '{n} file was not deleted. {why}': '{n} archivo no se ha borrado. {why}', '{n} files were not deleted. {why}': '{n} archivos no se han borrado. {why}',
  '{name} was not put back. {why}': '{name} no se ha restaurado. {why}', '{n} file was not put back. {why}': '{n} archivo no se ha restaurado. {why}', '{n} files were not put back. {why}': '{n} archivos no se han restaurado. {why}',
  // Search, filters, selecting
  'Search names': 'Buscar por nombre', 'Search names (Ctrl+F)': 'Buscar por nombre (Ctrl+F)', 'Clear the search': 'Borrar la búsqueda', 'Quick filters': 'Filtros rápidos',
  'Older than 6 months': 'Más de 6 meses', 'Not changed in the last 6 months': 'Sin cambios en los últimos 6 meses', 'Over 100 MB': 'Más de 100 MB', 'Files larger than 100 MB': 'Archivos de más de 100 MB', 'Old installers': 'Instaladores viejos', 'Setup files older than 30 days': 'Archivos de instalación de más de 30 días',
  'No files match': 'Ningún archivo coincide', '{n} file is hidden by your search or filters.': 'Tu búsqueda o tus filtros ocultan {n} archivo.', '{n} files are hidden by your search or filters.': 'Tu búsqueda o tus filtros ocultan {n} archivos.', 'Show all files': 'Mostrar todos los archivos',
  'Select': 'Seleccionar', 'Selected files': 'Archivos seleccionados', '{n} selected, {size}': 'Selección: {n}, {size}', 'Click files below to select them': 'Haz clic en los archivos de abajo para seleccionarlos', 'Select all': 'Seleccionar todo', 'Select none': 'No seleccionar nada', 'Cancel': 'Cancelar',
  'Delete {n} file?': '¿Borrar {n} archivo?', 'Delete {n} files?': '¿Borrar {n} archivos?', '{size} in total.': '{size} en total.',
  // Duplicates
  'Find duplicates': 'Buscar duplicados', 'Duplicates': 'Duplicados', 'Comparing files': 'Comparando archivos', 'No duplicates in this folder.': 'No hay duplicados en esta carpeta.', 'Back to the files': 'Volver a los archivos',
  'Identical files side by side. Click one to change what happens to it.': 'Archivos idénticos, uno al lado del otro. Haz clic en uno para cambiar lo que pasa con él.', '{n} identical files, {size} each': '{n} archivos idénticos de {size}',
  'Delete {n} file, {size}': 'Borrar {n} archivo, {size}', 'Delete {n} files, {size}': 'Borrar {n} archivos, {size}', 'One copy always stays. Choose another one to keep first.': 'Siempre se queda una copia. Elige antes otra para guardar.',
  // Previews
  'No preview for this file.': 'No hay vista previa de este archivo.', 'No preview for this type.': 'No hay vista previa para este tipo.', 'This file is empty.': 'Este archivo está vacío.', 'Opening the file': 'Abriendo el archivo',
  'Previews are off for this type. Turn them on in Settings.': 'Las vistas previas están desactivadas para este tipo. Actívalas en Ajustes.', 'No preview. The file may be damaged or locked with a password.': 'Sin vista previa. El archivo puede estar dañado o protegido con contraseña.',
  'This video type cannot be played here.': 'Este tipo de vídeo no se puede reproducir aquí.', 'This sound type cannot be played here.': 'Este tipo de sonido no se puede reproducir aquí.', 'Press Play to listen.': 'Pulsa Reproducir para escuchar.',
  'Play or pause (Space)': 'Reproducir o pausar (Espacio)', 'Play': 'Reproducir', 'Pause': 'Pausar', 'Up and Down arrow keys skip 5 seconds': 'Las flechas arriba y abajo saltan 5 segundos', 'Sound (M)': 'Sonido (M)', 'Volume': 'Volumen', 'Mute': 'Silenciar', 'Unmute': 'Activar el sonido', 'Muted': 'Silenciado',
  'This is the start of a longer document.': 'Este es el principio de un documento más largo.', 'Chart or diagram': 'Gráfico o diagrama', 'Showing the first {n} of {all} slides.': 'Se muestran las primeras {n} de {all} diapositivas.', 'This sheet is empty.': 'Esta hoja está vacía.',
  'Showing the first {n} rows.': 'Se muestran las primeras {n} filas.', 'Showing the first {n} of {all} sheets.': 'Se muestran las primeras {n} de {all} hojas.', 'This is the start of the book.': 'Este es el principio del libro.', 'Showing the first {n} files.': 'Se muestran los primeros {n} archivos.', 'A password is needed to unpack this.': 'Se necesita una contraseña para descomprimirlo.',
  '{n} file inside, {size} when unpacked': '{n} archivo dentro, {size} al descomprimir', '{n} files inside, {size} when unpacked': '{n} archivos dentro, {size} al descomprimir',
  // Deleted files
  '{name}: all sorted': '{name}: todo revisado', 'Deleted files': 'Archivos borrados', 'Put back': 'Restaurar', 'Put back {name}': 'Restaurar {name}', '{size}, from {folder}': '{size}, de {folder}',
  '{n} file in the Recycle Bin, {size}. Empty the bin to free up the space.': '{n} archivo en la papelera, {size}. Vacía la papelera para liberar el espacio.', '{n} files in the Recycle Bin, {size}. Empty the bin to free up the space.': '{n} archivos en la papelera, {size}. Vacía la papelera para liberar el espacio.',
  'No files here. Files inside its subfolders are not shown.': 'Aquí no hay archivos. Los de las subcarpetas no se muestran.', 'You have already decided on every file here.': 'Ya has decidido sobre todos los archivos de aquí.', 'Nothing was deleted.': 'No se ha borrado nada.',
  // Settings
  'Close settings': 'Cerrar los ajustes', 'Appearance': 'Apariencia', 'Preferences': 'Preferencias', 'Keyboard': 'Teclado', 'About': 'Acerca de', 'Changes apply right away.': 'Los cambios se aplican al momento.',
  'Theme': 'Tema', 'Accent color': 'Color de acento', 'Light': 'Claro', 'Dark': 'Oscuro', 'Same as Windows': 'Igual que Windows', 'Violet': 'Violeta', 'Blue': 'Azul', 'Cyan': 'Cian', 'Amber': 'Ámbar', 'Graphite': 'Grafito', 'Custom': 'Otro', 'Choose a color': 'Elegir un color', 'Choose a custom accent color': 'Elegir un color de acento propio',
  'Practice mode': 'Modo de práctica', 'Shows Demo files in the left column, for trying the app without touching your own files.': 'Muestra archivos de prueba en la columna izquierda para probar la aplicación sin tocar los tuyos.',
  'Look for updates': 'Buscar actualizaciones', 'Asks GitHub for a newer version when the app opens. Nothing about you or your files is sent.': 'Pregunta a GitHub si hay una versión nueva al abrir la aplicación. No se envía nada sobre ti ni sobre tus archivos.',
  'Remember kept files': 'Recordar los archivos guardados', 'Files you keep stay hidden the next time you open the folder. A file that changed comes up again.': 'Los archivos que guardas quedan ocultos la próxima vez que abras la carpeta. Si un archivo cambia, vuelve a aparecer.', 'Language': 'Idioma',
  'File previews': 'Vistas previas de archivos', 'All file previews': 'Todas las vistas previas', 'Shows what is inside a file. Types that are off show only their icon.': 'Muestra lo que hay dentro de un archivo. Los tipos desactivados solo muestran su icono.',
  'Excel and tables': 'Excel y tablas', 'Text and code': 'Texto y código', 'txt, json, html, and other files with plain text': 'txt, json, html y otros archivos de texto sin formato', 'E-books': 'Libros electrónicos', 'Archives': 'Archivos comprimidos', 'Fonts': 'Fuentes',
  'These work while a file is on screen.': 'Funcionan mientras hay un archivo en pantalla.', 'Select several files below': 'Seleccionar varios archivos de abajo', 'Click': 'Clic', 'Space': 'Espacio', 'Play or pause': 'Reproducir o pausar', 'Skip 5 seconds, or scroll a document': 'Saltar 5 segundos o desplazar un documento', 'Sound on or off': 'Activar o silenciar el sonido', 'Open settings': 'Abrir los ajustes',
  'Opens in your browser': 'Se abre en tu navegador',
  'More to come...': 'Pronto habrá más...',
  'Other apps': 'Otras aplicaciones', 'More from Mei. Free and open source.': 'Más de Mei. Gratis y de código abierto.', 'The Windows services app, rebuilt: fast, clear, and with search. Start, stop, undo changes and save snapshots.': 'La aplicación de servicios de Windows, rehecha: rápida, clara y con búsqueda. Inicia, detén, deshaz cambios y guarda instantáneas.', 'View on GitHub': 'Ver en GitHub',
  'Top bar': 'Barra superior', 'Choose what is shown above your files. This hides only buttons, never files.': 'Elige lo que se muestra encima de tus archivos. Solo se ocultan botones, nunca archivos.', 'Search and filters': 'Búsqueda y filtros', 'Tools': 'Herramientas', 'When this is off, click a type again to see all files.': 'Si está desactivado, haz clic otra vez en un tipo para ver todos los archivos.', 'When this is off, Ctrl+F is off too.': 'Si está desactivada, Ctrl+F tampoco funciona.', 'Ctrl+click on the files below always works.': 'Ctrl+clic en los archivos de abajo funciona siempre.',
  // Statistics
  'Statistics': 'Estadísticas',
  'Changes apply right away. Everything stays on this computer.': 'Los cambios se aplican al instante. Todo se queda en este equipo.',
  'All-time total (Recommended)': 'Total histórico (Recomendado)',
  'Adds up the size of every file you delete and shows it in the left column. While this is off, nothing is added. Your total so far is kept.': 'Suma el tamaño de cada archivo que borras y lo muestra en la columna izquierda. Si está desactivado, no se suma nada. Tu total hasta ahora se conserva.',
  // Recycle Bin
  'Empty Recycle Bin': 'Vaciar la papelera',
  'Recycle Bin is empty': 'Papelera vacía',
  'Emptying...': 'Vaciando...',
  '{n} item, {size}': '{n} elemento, {size}',
  '{n} items, {size}': '{n} elementos, {size}',
  'Empty the Recycle Bin?': '¿Vaciar la papelera?',
  '{n} item, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} elemento, {size}, se borrará para siempre. Incluye todo lo que hay en la papelera, también lo que borraste fuera de Tinderust. No se puede deshacer.',
  '{n} items, {size}, will be deleted for good. This is everything in the bin, also what you deleted outside Tinderust. You cannot undo this.': '{n} elementos, {size}, se borrarán para siempre. Incluye todo lo que hay en la papelera, también lo que borraste fuera de Tinderust. No se puede deshacer.',
  '{n} item is still in the Recycle Bin. Another program may be using it.': '{n} elemento sigue en la papelera. Puede que otro programa lo esté usando.',
  '{n} items are still in the Recycle Bin. Another program may be using them.': '{n} elementos siguen en la papelera. Puede que otro programa los esté usando.',
  'Recycle Bin emptied, {size} freed.': 'Papelera vaciada, {size} liberados.',
  'The files you deleted are no longer in the Recycle Bin.': 'Los archivos que borraste ya no están en la papelera.',
  'Windows did not empty the Recycle Bin.': 'Windows no vació la papelera.',
  // Updates
  'What\'s new': 'Novedades', 'Update now': 'Actualizar', 'Update later': 'Más tarde', 'Update available': 'Versión nueva', 'Downloading': 'Descargando', 'Restarting': 'Reiniciando', 'Update failed': 'Error al actualizar', 'Try again': 'Reintentar', 'Download': 'Descargar',
  'Checking': 'Comprobando', 'Check for updates': 'Buscar actualizaciones', 'You have the latest version': 'Tienes la última versión', 'Version {version} is ready.': 'La versión {version} está lista.', 'Version {version}. You can keep going.': 'Versión {version}. Puedes seguir.',
  'You will be back in a moment.': 'Volverás en un momento.', 'You can download it from the website instead.': 'También puedes descargarla desde el sitio web.', 'Updated to version {version}.': 'Actualizado a la versión {version}.',
  // Warnings
  'Open {name}?': '¿Abrir {name}?', 'Open anyway': 'Abrir de todos modos', 'Deleted files go to the Recycle Bin, so you can still put them back.': 'Los archivos borrados van a la papelera, así que aún puedes restaurarlos.',
  'This folder is part of AppData, where apps keep their settings and data. Deleting files here can reset or break an app.': 'Esta carpeta es parte de AppData, donde las aplicaciones guardan sus ajustes y datos. Borrar archivos aquí puede restablecer o estropear una aplicación.',
  'This is your whole user folder. Some programs keep their settings directly in it.': 'Esta es toda tu carpeta de usuario. Algunos programas guardan sus ajustes directamente en ella.',
  'Folders starting with a dot hold settings and keys. Deleting files here can break a program or lock you out of an account.': 'Las carpetas que empiezan por un punto contienen ajustes y claves. Borrar archivos aquí puede estropear un programa o dejarte sin acceso a una cuenta.',
  '{path} looks like a code project. Deleting single files can break it.': '{path} parece un proyecto de código. Borrar archivos sueltos puede estropearlo.',
  // Messages from the program
  'This list is out of date. Open the folder again.': 'Esta lista está desactualizada. Abre la carpeta otra vez.', 'That folder cannot be opened.': 'Esa carpeta no se puede abrir.', 'The folder has moved. Open it again.': 'La carpeta se ha movido. Ábrela otra vez.', 'That file is already being handled.': 'Ese archivo ya se está procesando.',
  'It is no longer in the folder.': 'Ya no está en la carpeta.', 'It is no longer a regular file.': 'Ya no es un archivo normal.', 'It changed since you opened the folder.': 'Ha cambiado desde que abriste la carpeta.', 'It cannot be put back from here. Check the Recycle Bin.': 'No se puede restaurar desde aquí. Mira en la papelera.',
  'The copy you chose to keep has changed or is gone.': 'La copia que elegiste guardar ha cambiado o ya no está.', 'The list of kept files could not be saved.': 'No se pudo guardar la lista de archivos guardados.', 'The folder window did not open. {why}': 'La ventana para elegir la carpeta no se abrió. {why}',
  'It cannot be read.': 'No se puede leer.', 'Too large to load at once.': 'Demasiado grande para cargarlo de una vez.',
  'Network folders are off limits. Files deleted there skip the Recycle Bin.': 'Las carpetas de red no están permitidas. Los archivos borrados ahí no pasan por la papelera.', 'No folder was chosen.': 'No se eligió ninguna carpeta.', 'Use a full path, such as C:\\Users\\you\\Downloads.': 'Usa una ruta completa, como C:\\Users\\tu\\Downloads.',
  'That folder does not exist or cannot be opened.': 'Esa carpeta no existe o no se puede abrir.', 'That is a file. Choose the folder it is in.': 'Eso es un archivo. Elige la carpeta en la que está.', 'That is a whole drive. Choose a folder inside it.': 'Eso es una unidad entera. Elige una carpeta dentro de ella.',
  'Only internal drives are allowed. Files deleted from other drives may skip the Recycle Bin.': 'Solo se permiten unidades internas. Los archivos borrados de otras unidades pueden no pasar por la papelera.', 'Windows needs that folder.': 'Windows necesita esa carpeta.',
  'Windows or your apps need {path}. Nothing in it can be deleted here.': 'Windows o tus aplicaciones necesitan {path}. Aquí no se puede borrar nada de su contenido.', 'That holds every user account on this PC.': 'Esa carpeta contiene todas las cuentas de usuario de este PC.', 'That belongs to another user account.': 'Esa carpeta pertenece a otra cuenta de usuario.', 'That is this app\'s own folder.': 'Esa es la carpeta de esta aplicación.',
  'It does not fit in the Recycle Bin, or the bin is turned off.': 'No cabe en la papelera, o la papelera está desactivada.', 'Another program is using it.': 'Otro programa lo está usando.', 'Windows denied access to it.': 'Windows ha denegado el acceso.', 'Windows did not delete it.': 'Windows no lo ha borrado.',
  'It is no longer in the Recycle Bin.': 'Ya no está en la papelera.', 'Another file now has that name. Restore it from the Recycle Bin.': 'Ahora otro archivo tiene ese nombre. Restáuralo desde la papelera.',
  'The address is not secure.': 'La dirección no es segura.', 'GitHub could not be reached. Check your internet connection.': 'No se pudo conectar con GitHub. Comprueba tu conexión a internet.', 'GitHub answered with error {status}. Try again later.': 'GitHub respondió con el error {status}. Inténtalo más tarde.', 'The download is larger than expected.': 'La descarga es más grande de lo esperado.',
  'GitHub sent an answer that could not be read.': 'No se pudo leer la respuesta de GitHub.', 'Check for updates first.': 'Busca primero actualizaciones.', 'The download was damaged, so it was not installed.': 'La descarga estaba dañada, así que no se instaló.', 'Download the update first.': 'Descarga primero la actualización.', 'This folder does not allow changes.': 'Esta carpeta no permite cambios.',
  'The new version could not start, so nothing was changed. {why}': 'La nueva versión no pudo iniciarse, así que no se cambió nada. {why}',
  // Install and remove window
  'Remove Tinderust?': '¿Quitar Tinderust?', 'Your files stay where they are, and so does your Recycle Bin.': 'Tus archivos se quedan donde están, y tu papelera también.', 'Also remove my settings': 'Quitar también mis ajustes', 'Remove': 'Quitar', 'Removing': 'Quitando',
  'Update to Tinderust {version}': 'Actualizar a Tinderust {version}', 'Install Tinderust {version}': 'Instalar Tinderust {version}', 'Your folders and settings are kept.': 'Tus carpetas y ajustes se conservan.', 'Only for you, so Windows does not ask for a password.': 'Solo para ti, así que Windows no pide contraseña.',
  'Desktop shortcut': 'Acceso directo en el escritorio', 'Update': 'Actualizar', 'Install': 'Instalar', 'Installing': 'Instalando', 'Tinderust was removed': 'Tinderust se ha quitado', 'You can close this window.': 'Puedes cerrar esta ventana.',
  'Windows did not say where apps go.': 'Windows no indicó dónde van las aplicaciones.', 'The setup file could not be read. {why}': 'No se pudo leer el archivo de instalación. {why}', 'The program could not be copied. {why}': 'No se pudo copiar el programa. {why}', 'There is no Start menu folder.': 'No existe la carpeta del menú Inicio.',
  'The Start menu shortcut could not be made. {why}': 'No se pudo crear el acceso directo del menú Inicio. {why}', 'Tinderust could not start. {why}': 'Tinderust no pudo iniciarse. {why}', 'This copy of Tinderust was not installed. Delete its file to remove it.': 'Esta copia de Tinderust no se instaló. Borra su archivo para quitarla.',
  // Mac and Linux
  'Only folders inside your own user folder can be opened.': 'Solo se pueden abrir carpetas dentro de tu carpeta personal.',
  'Only folders on the same drive as your user folder can be opened. Files deleted from other drives may skip the Recycle Bin.': 'Solo se pueden abrir carpetas de la misma unidad que tu carpeta personal. Los archivos borrados de otras unidades pueden no pasar por la papelera.',
  'That is the inside of an app or a library. Deleting single files there can break it.': 'Es el interior de una aplicación o de una fototeca. Borrar archivos sueltos ahí puede estropearla.',
  'Use a full path, such as /home/you/Downloads.': 'Usa una ruta completa, por ejemplo /home/tu/Downloads.',
  'Everything in the bin will be deleted for good, also what you deleted outside Tinderust. You cannot undo this.': 'Todo lo que hay en la papelera se borrará para siempre, también lo que borraste fuera de Tinderust. No se puede deshacer.',
  'Recycle Bin emptied.': 'Papelera vaciada.',
  'macOS did not let Tinderust empty the Trash. Allow it in System Settings, Privacy & Security, Automation, or empty it in Finder.': 'macOS no dejó que Tinderust vaciara la papelera. Permítelo en Ajustes del Sistema, Privacidad y seguridad, Automatización, o vacíala en el Finder.',
  'Version {version} is ready on the website.': 'La versión {version} está disponible en el sitio web.',
} };

/** Which system this runs on: windows, mac or linux. */
const SYSTEM = /^Mac/.test(navigator.platform) ? 'mac' : /^Win/.test(navigator.platform) ? 'windows' : 'linux';
document.documentElement.dataset.system = SYSTEM;
/** The texts are written for Windows. Elsewhere these words take the names that system uses. The order counts. */
const NAMES = SYSTEM === 'windows' ? {} : {
  en: [['Same as Windows', 'Same as the system'], ['Recycle Bin', 'Trash'], [/\bthe bin\b/g, 'the Trash']],
  tr: [['Windows ile aynı', 'Sistemle aynı'], ['Geri Dönüşüm Kutun', 'Çöp Sepetin'], ['Geri Dönüşüm Kutusu', 'Çöp Sepeti'], [/kutuyu boşalt/g, 'çöpü boşalt'], [/Kutuyu boşalt/g, 'Çöpü boşalt'], ['Kutu boş', 'Çöp boş']],
  fr: [['Comme Windows', 'Comme le système']],
  es: [['Igual que Windows', 'Igual que el sistema']],
};
const named = (text) => {
  if (SYSTEM === 'windows') return text;
  // Endings follow the last vowel, and Sepeti has another one than Kutusu: Kutusunda, but Sepetinde.
  if (language === 'tr') text = text.replace(/Geri Dönüşüm Kutu(su)?n(['’]?)([dt]?)([aıu])/g, (all, its, mark, d, vowel) => `Çöp Sepetin${mark}${d}${vowel === 'a' ? 'e' : 'i'}`);
  for (const [from, to] of NAMES[language] ?? []) text = text.replaceAll(from, to);
  text = text.replaceAll('Windows', SYSTEM === 'mac' ? 'macOS' : 'Linux');
  if (SYSTEM === 'mac') text = text.replaceAll('Ctrl+', '⌘').replaceAll('d’AppData', 'de la Bibliothèque').replaceAll('AppData', { tr: 'Kitaplık', es: 'Biblioteca' }[language] ?? 'Library').replace(/\bPC\b/g, 'Mac');
  return text;
};
/** The key for shortcuts: Cmd on a Mac, Ctrl elsewhere. */
const withCtrl = (e) => (SYSTEM === 'mac' ? e.metaKey : e.ctrlKey);

/** 'system' follows the language of the system. */
const savedLanguage = () => { const saved = localStorage.getItem('language'); return Object.hasOwn(LANGUAGES, saved ?? '') ? saved : 'system'; };
let language;
function useLanguage(choice) {
  if (choice) localStorage.setItem('language', choice);
  const saved = savedLanguage(), windows = navigator.language.slice(0, 2);
  language = saved !== 'system' ? saved : Object.hasOwn(LANGUAGES, windows) ? windows : 'en';
  document.documentElement.lang = language;
}
useLanguage();
/** The text in the chosen language, with its {values} filled in. */
function t(text, values = {}) {
  const line = named(WORDS[language]?.[text] ?? text);
  return line.replace(/\{(\w+)\}/g, (all, name) => values[name] ?? all);
}
/** Messages from the program arrive in English and complete, so those with a value in them are taken apart first. */
function translateMessage(message) {
  // English has no list of its own. Any other one knows the sentences, which elsewhere than on Windows need other names.
  const words = WORDS[language] ?? (SYSTEM === 'windows' ? {} : WORDS.tr);
  if (Object.hasOwn(words, message)) return t(message);
  for (const text in words) {
    if (!/\{(path|why|status)\}/.test(text) || /\{(name|n)\}/.test(text)) continue;
    const parts = text.split(/\{(\w+)\}/), escape = (part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const found = new RegExp(`^${parts.map((part, i) => (i % 2 ? `(?<${part}>.+)` : escape(part))).join('')}$`, 's').exec(message);
    if (found) return t(text, found.groups);
  }
  return message;
}
/** Texts that are part of the page itself. The first call remembers their English version. */
let fixed = null;
function translatePage() {
  if (!fixed) {
    fixed = [];
    const known = (text) => Object.values(WORDS).some((words) => Object.hasOwn(words, text));
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
    for (let node = walk.nextNode(); node; node = walk.nextNode()) {
      if (node.nodeType === Node.TEXT_NODE) {
        const text = node.data.trim(), full = node.data;
        if (known(text)) fixed.push(() => { node.data = full.replace(text, () => t(text)); });
      } else for (const name of ['title', 'aria-label', 'placeholder']) {
        const text = node.getAttribute(name);
        if (text && known(text)) fixed.push(() => node.setAttribute(name, t(text)));
      }
    }
  }
  for (const write of fixed) write();
}
