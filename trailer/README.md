# Fragman

Yeni Yaratılış'ın birinci çağına dayanan ~49 sn'lik fragman: Blender'da
oyunun kendi modelleriyle lore sahneleri + oyun içi kayıt + oyunun müziği.

1. Blender çekimleri (640×360, PS2 görünümü için kurguda büyütülür):

       for n in janlon meclis michael lucifer suphe efendiler son; do
         blender -b -P blender/trailer.py -- $n; done

   Tek kare denemesi: `EW_STILL=1,75 blender -b -P blender/trailer.py -- meclis`

2. Oyun içi kayıt (`src/rec.rs`; zaman kare başına 1/30 sn, arayüz gizli):

       cargo build --release
       rec() { d=$1; shift; env EW_REC=trailer/rec/$d EW_MUTE=1 EW_NOSAVE=1 EW_SEED=4 "$@" ./target/release/eternal-war; }
       rec a EW_REC_SECS=45 EW_REC_CAM="0,8,6,-20,12,42;45,14,6,25,11,38"
       rec b EW_SHOT_MOON=1 EW_REC_SECS=30 EW_REC_CAM="0,12,6,10,10,34;30,14,6,-15,12,44"
       rec c EW_REC_FROM=24 EW_REC_SECS=16 EW_REC_CAM="0,12,5,30,7.5,30;16,14,6,55,6.5,26"

   `EW_REC_CAM` anahtarları `sn,x,z,yaw°,uzaklık,eğim°`; savaş tohumdan
   belirlenir, aynı tohum aynı savaşı yeniden oynar.

3. Kurgu: `python3 trailer/build.py` → `trailer/out/eternal-war-trailer.mp4`.

4. Seslendirme (Kokoro-82M, yerel): `~/.local/share/kokoro/venv/bin/python trailer/narrate.py bm_george` (ya da `am_onyx`); kurgu `EW_VOICE` ile sesi seçer (`yok` = seslendirmesiz). Müzik anlatıcı konuşurken kısılır.
