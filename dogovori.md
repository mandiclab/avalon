# Dogovori

Sve Å¡to je dogovoreno za Avalon. NiÅ¡ta se ne radi mimo ovoga: nova ideja se
prvo predloÅ¾i, pa tek kad je odobrena upisuje se ovde i pravi.

## Cilj

- Avalon je open-source launcher za igre u stilu konzole (PS2 nostalgija),
  zamena za Steam Big Picture, za PC na TV-u.
- Radi na Windowsu i Linuxu, Mac ako je moguÄe.
- Za sada samo Steam. Kasnije sistem dodataka (addon) i prodavnica dodataka
  preko Äistog API-ja.
- "DuÅ¡a" i easter eggovi su odloÅ¾eni, ne prave se dok se ne dogovore.

## Pravila rada

- Kod je inÅ¾enjerski Äist, jasan, skalabilan i optimizovan.
- Sve se prvo predloÅ¾i, pa tek onda radi. Bez pisanja pa brisanja.
- Svaka promena dizajna ili ponaÅ¡anja se upiÅ¡e u ovaj fajl.

## Tehnika

- Tauri 2: Rust jezgro + web interfejs (Svelte 5, TypeScript, Vite).
- `crates/avalon-core`: igre, izvori igara (`GameSource`), katalog, biblioteka.
  Ne zna za Steam ni za Tauri.
- `crates/avalon-steam`: Äita instalirane igre i grafiku direktno sa diska,
  pokreÄe igre preko Steama (`steam://rungameid/`) da rade overlay, cloud i achievementi.
- `src-tauri`: prozor i komande koje interfejs zove.
- `ui`: interfejs. Gamepad i tastatura se pretvaraju u iste akcije.
- Pokretanje: `open.bat` (dupli klik).

## Biblioteka

- Na poÄetku nema igara. Igre se dodaju ruÄno preko ploÄice **+** na kraju reda.
- "Add games" prikazuje sve instalirane igre po abecedi: veliko podebljano slovo,
  ispod njega omoti igara na to slovo. Brojevi i znaci idu pod **#** na poÄetak.
- "Add games" prikazuje sve igre koje posedujeÅ¡ na Steamu, i neinstalirane. Spisak
  se Äita sa diska (Steam keÅ¡ i `appinfo.vdf`), bez prijave i bez API kljuÄa.
  Napomena: na raÄunaru sa viÅ¡e Steam naloga vide se igre sa svih naloga.
- Sve igre su u boji i iste veliÄine. Samo izabrana igra (kursor) je uveÄana, sa belim
  okvirom i odsjajem. Na omotima nema nikakvih oznaka.
- Gore stoji ime izabrane igre i njen status: "In library" ili "Not in library",
  plus "Not installed" ako nije instalirana.
- **A** na neinstaliranoj igri na poÄetnom ekranu otvara Steamov prozor za instalaciju.
- **A** dodaje ili uklanja igru, **B** vraÄa nazad.
- Povratak iz "Add games" vraÄa izbor na ploÄicu **+**.
- Na poÄetnom ekranu igre su poreÄane po tome Å¡ta je poslednje igrano.
- Spisak se Äuva u `library.json` u podacima aplikacije.
- Prikazuju se samo igre: Steam alatke i programi (OBS, Krita, Blender...) se ne prikazuju.

## Izgled

- OÅ¡tro i minimalistiÄki.
- Pozadina izabrane igre preko celog ekrana, igre u redu na dnu ekrana.
- Omoti su uspravni (2:3), kao kutije diskova.
- Nigde nema zaobljenih ivica.
- Okvir izabrane igre je beo i ide taÄno uz ivicu omota, bez razmaka.
- Font: Montserrat, ugraÄen u aplikaciju.
- Neizabrane igre su blago zatamnjene.
- Tekst u aplikaciji je za sada na engleskom.

## Grafika

- Pozadina: Steam `library_hero_2x.jpg` (3840x1240) sa Steam servera, iste verzije
  kao lokalna slika, skine se jednom i Äuva na disku. Ako ne moÅ¾e, koristi se
  lokalna slika iz Steam keÅ¡a.
- Omoti i logo iz lokalnog Steam keÅ¡a.
- Pozadine se smenjuju: prvo glavna (hero), pa screenshotovi igre sa Steam
  prodavnice (do 8, 1920x1080), svaka po 12 s, pa ispoÄetka. Prelaz je ista
  animacija kao zamena pozadine. Bez interneta ostaje samo glavna.
- AI upscale (Real-ESRGAN) je opcija za kasnije, ako 2x pozadine ne budu dovoljno oÅ¡tre na 4K.

## Animacije

Sve animacije koriste iste Å¡ablone, definisane na jednom mestu
(`ui/src/lib/motion.ts`). Nema odskakanja (bounce) ni preterivanja.

| Å ablon    | Trajanje | Kriva                 | Za Å¡ta                                      |
| --------- | -------- | --------------------- | ------------------------------------------- |
| Scena     | 650 ms   | brz poÄetak, neÅ¾an kraj | Zamena pozadine, prelaz izmeÄu ekrana     |
| Element   | 280 ms   | brz poÄetak, neÅ¾an kraj | Izbor igre, skrol reda, naslov            |
| Mikro     | 160 ms   | brz poÄetak, neÅ¾an kraj | Boja okvira, zatamnjenje                  |
| Odsjaj    | 1800 ms  | blag poÄetak i kraj   | Odsjaj preko igre kad se izabere            |
| Pan       | 30 s     | kreÄe odmah, usporava pred kraj | Spori pomak pozadine levo-desno   |
| Slajd     | 12 s     | —                     | Koliko dugo stoji jedna pozadina pre sledeÄe |

- Zamena pozadine: stara pozadina blago klizi udesno uz mali zoom i nestaje,
  nova dolazi sa leve strane i smiruje se iz blagog zooma. Uvek u istom smeru,
  bez obzira da li se ide levo ili desno, jer i pan ide sa leva na desno.
- Pan pozadine kreÄe odmah Äim se igra izabere.
- Skrol kroz igre je kratak i "snappy". Izabrana igra stoji levo, red klizi ispod nje.
- Izabrana igra se blago uveÄa (bez odskoka) i preko nje preÄe odsjaj.
- Naslov izabrane igre ulazi odozdo.
- Prelaz izmeÄu poÄetnog ekrana i "Add games": ekran koji odlazi nestaje uz blago
  smanjenje, ekran koji dolazi se pojavljuje iz blagog uveÄanja.
- Animacije moraju biti glatke i na 60 Hz: animiraju se samo pomeranje, veliÄina i
  providnost (rade na grafiÄkoj), a nova pozadina se prvo potpuno uÄita pa tek
  onda kreÄe prelaz.
