# Çevrim içi eşleşme değerlendirmesi

Tek savaşın başlangıç verileri ve eylemleri deterministik. Yerel testte bir savaşın hamleleri yeniden oynatıldığında tur, sıra, kazanan, rastgele sayı üretecinin durumu, konumlar ve canlar eşleşiyor. Bu, bağlantı koptuktan sonra durumun geri yüklenmesi için kullanılabilir.

İki yaklaşım var. Oyunculardan birinin oturumu barındırması ayrı sunucu maliyetini azaltır. Bağlantı kurulumu, ev sahibinin ayrılması ve zarların önceden bilinebilmesi sorun olur. Ortak sunucu, eylemleri sırayla doğrulayabilir ve bağlantı yenilendiğinde iki oyuncuyu aynı tura döndürebilir. Karşılığında sunucu işletmek gerekir.

İlk deneme için davet kodlu, sunucu yönetimli tek savaş öneriyorum. Sunucu sıra, taraf, hedef, hamle numarası ve oyun sürümünü denetlemeli. İstemciye gelecekteki zarların tohumunu vermeden yalnız gerçekleşmiş zarları ve hamle sonuçlarını göndermeli. Mevcut yerel kayıt biçimi tohumu içerdiğinden ağ iletisi olarak doğrudan kullanılamaz. İlk kabul denemeleri yinelenen hamle, sıra dışı komut, sürüm uyuşmazlığı ve bağlantı kesilip geri gelmesi olmalı.

Bu değerlendirme yerel kod ve testlere dayanır. Ağ hizmeti kurulmadı. İki kişilik oyun aynı bilgisayarda sırayla oynanıyor.
