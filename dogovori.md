# Dogovori

Sve što je dogovoreno za avalon. Ništa se ne radi mimo ovoga: nova ideja se
prvo predloži, pa tek kad je odobrena upisuje se ovde i pravi.

## Cilj

- avalon je open-source launcher za igre u stilu konzole (PS2 nostalgija),
  zamena za Steam Big Picture, za PC na TV-u.
- Radi na Windowsu i Linuxu, Mac ako je moguće.
- Za sada samo Steam. Kasnije sistem dodataka (addon) i prodavnica dodataka
  preko čistog API-ja.
- "Duša" i easter eggovi se prave samo kad se dogovore (vidi "Duša" ispod).

## Pravila rada

- Kod je inženjerski čist, jasan, skalabilan i optimizovan.
- Sve se prvo predloži, pa tek onda radi. Bez pisanja pa brisanja.
- Svaka promena dizajna ili ponašanja se upiše u ovaj fajl.
- **Svaka animacija mora da radi glatko na 60 Hz** (animiraju se samo pomeranje,
  veličina i providnost) **i da bude nežna, lepa, prefinjena i premium.** Bez
  naglih pokreta i bez odskoka. Ovo važi za sve što se ikad doda.

## Tehnika

- Tauri 2: Rust jezgro + web interfejs (Svelte 5, TypeScript, Vite).
- `crates/avalon-core`: igre, izvori igara (`GameSource`), katalog, biblioteka.
  Ne zna za Steam ni za Tauri.
- `crates/avalon-steam`: čita instalirane igre i grafiku direktno sa diska,
  pokreće igre preko Steama (`steam://rungameid/`) da rade overlay, cloud i achievementi.
- `src-tauri`: prozor i komande koje interfejs zove.
- `ui`: interfejs. Gamepad i tastatura se pretvaraju u iste akcije.
- Pokretanje: `open.bat` (dupli klik).

## Biblioteka

- Na početku nema igara. Igre se dodaju ručno preko pločice **+** na kraju reda.
- "Add games" prikazuje sve instalirane igre po abecedi: veliko podebljano slovo,
  ispod njega omoti igara na to slovo. Brojevi i znaci idu pod **#** na početak.
- "Add games" prikazuje sve igre koje poseduješ na Steamu, i neinstalirane. Spisak
  se čita sa diska (Steam keš i `appinfo.vdf`), bez prijave i bez API ključa.
  Napomena: na računaru sa više Steam naloga vide se igre sa svih naloga.
- Sve igre su u boji i iste veličine. Uvećana je samo igra pod kursorom (beli okvir i
  odsjaj). Dodate igre imaju trajni beli okvir, bez uvećanja. Neinstalirane igre su
  zatamnjene (ne crno-bele), i to važi i na početnom ekranu. Na omotima nema drugih oznaka.
- Kad se igra doda ili ukloni, omot se nežno utisne i vrati, kao pritisnuto dugme,
  dok se okvir pojavi ili nestane. Animacija ostaje unutar omota.
- Skrolovanje u "Add games" i biblioteci je jedno neprekidno klizanje koje prati
  kursor, i kad se brzo ide gore-dole.
- Gore stoji ime izabrane igre i njen status: "In library" ili "Not in library",
  plus "Not installed" ako nije instalirana.
- **A** na neinstaliranoj igri na početnom ekranu otvara Steamov prozor za instalaciju.
- **A** dodaje ili uklanja igru, **B** vraća nazad.
- Red na početnom ekranu: pločica biblioteke (4 kvadrata), pločica Home (kućica), igre, **+**, olovka.
- Kad je kursor na pločici Home ili na pločici biblioteke levo od nje, ceo red je blago
  podignut, da se ispod vidi početak sadržaja koji će tu doći. Na igrama, **+** i olovci
  red je na svom mestu.
- Kućica: krov bez vrata, krov viri sa strane preko zidova; iste tanke linije kao ostale ikonice.
  Pri otvaranju kursor stoji na pločici Home.
- Biblioteka: sve igre koje poseduješ, A do Z; **A** pokreće ili instalira, **B** nazad.
- U uređivanju se red igara podigne na sredinu ekrana, a pozadina se zatamni, da se
  jasno vidi da se igre slažu, a ne biraju. Kursor ostaje na olovci, red se ne
  pomera na početak. **A** na olovci završava uređivanje, kao i **B**.
- Olovka uključuje uređivanje. Prva funkcija je pomeranje: **A** podigne igru,
  levo/desno je nosi (igra koja se nosi je iznad ostalih, one prolaze ispod), **A** je spusti (čuva se), **B** otkaže pomeranje ili izađe
  iz uređivanja i ostaje na igri koja je izabrana. Desno gore piše šta koje dugme radi.
- Uputstva za dugmad koriste prave dugmiće kontrolera koji se poslednji koristio:
  Xbox Series (A, B), DualSense (krstić, kružić) ili tastatura (Enter, Esc, strelice).
  Minimalistički: ceo beo krug (ili D-pad) sa izrezanim simbolom, tastatura bela pločica.
  Slova A i B su iz Montserrata, krupna u krugu. Dok se ništa ne pritisne, prikazuje se Xbox.
- Povratak iz drugog ekrana vraća izbor na pločicu sa koje se otišlo.
- **Sistemski meni:** glavno dugme kontrolera (Xbox, PS...) ili Home na tastaturi otvara
  i zatvara meni preko svega: "Exit avalon" i "Shut down computer". Gore/dole bira,
  **A** izvršava, **B** zatvara. Pozadina se zatamni (to ostaje), meni se nežno pojavi.
  Svaka opcija je beli pravougaonik sa izrezanom ikonicom i tekstom (kroz slova se vidi
  scena iza), kao dugmići u uputstvima. Izabrana je malo veća, ostale su iste, nisu zatamnjene.
  Ikonice: vrata sa strelicom (Exit avalon) i znak za gašenje (Shut down computer).
  Xbox dugme na Windowsu čita Rust (XInput), jer ga pregledač ne vidi.
- Igre na početnom ekranu su u redosledu koji korisnik namesti; nova igra ide na kraj.
- Spisak se čuva u `library.json` u podacima aplikacije.
- Prikazuju se samo igre: Steam alatke i programi (OBS, Krita, Blender...) se ne prikazuju.

## Izgled

- Oštro i minimalistički.
- Pozadina izabrane igre preko celog ekrana, igre u redu na dnu ekrana.
- Omoti su uspravni (2:3), kao kutije diskova.
- Nigde nema zaobljenih ivica.
- Okvir izabrane igre je beo i ide tačno uz ivicu omota, bez razmaka.
- Font: Montserrat, ugrađen u aplikaciju.
- Neizabrane igre nisu zatamnjene. Zatamnjene su samo neinstalirane.
- Tekst u aplikaciji je za sada na engleskom.
- Ime se svuda piše malim slovima: **avalon** (prozor, aplikacija, dokumenti).
- **avalon tema** (opcija "Magla"): tamno teget-plava pozadina sa tri velika meka
  svetla (plavo, cijan, ljubičasto) koja veoma sporo plutaju. Stoji iza svih ekrana:
  vidi se na početnom ekranu kad nije izabrana igra (biblioteka, +, olovka), u
  Library i "Add games" iza omota, i na svim budućim ekranima. Pozadina igre je
  prekriva kad je igra izabrana. U Library i "Add games" omoti pri skrolovanju
  nestaju u providno ispod naslova, bez pune trake.
- Kad se sa igre pređe na pločicu bez igre, pozadina igre klizi i nestaje u temu,
  istim prelazom kao zamena pozadine.

## Duša

- **Svetla igara (napravljeno):** u temi za svaku igru iz reda na početnom ekranu
  lebdi mala svetla tačka u boji te igre: boja loga igre (Vice City roze, Red Dead
  crven), a sa omota samo kad je logo crno-beli ili ga nema. Boje koje su preblizu se
  pomere po krugu boja najviše 8°, da svaka ostane svoja; one koje su i dalje blizu
  razlikuju se po svetlini (svetlija, tamnija).
  Prečnik raste sa satima igranja (sati iz Steama, čitaju se sa diska), sve brže:
  0 h sitna vidljiva tačkica, 10 h primetna, 100 h solidna, 1000 h velika. Sjaj oko
  tačke je mali i fin (tri puta prečnik). Tačke blago svetlucaju, svaka svojim tempom.
- Tačke zauzimaju sav slobodan prostor: ravnomerno su raspoređene (bez grupisanja i
  praznih uglova) po celoj širini, a po visini do reda igara; desno od kraja reda
  (npr. na + i olovci) silaze do dna ekrana. Kad se red pomeri ili podigne, tačke
  nežno kliznu na nova mesta (Scena). U Library i "Add games" koriste ceo ekran.
  Mesto tačke zavisi od redosleda igre u redu, pokret je svoj za svaku igru. Nova
  igra ide na kraj, pa ostale tačke ostaju gde su; nova tačka se polako upali.
- **Gore sa Home pločice (samo odatle):** red se spusti (vidi se oko 60% omota na dnu), pozadina
  igre ustupi mesto temi, a uz svaku tačku piše ime igre i koliko je igrana ("128 h",
  "45 min", "Not played yet"). Tačke kliznu u oslobođeni prostor. Dole ili **B** vraća; levo/desno vraća i odmah
  pomera izbor dalje kroz red.
  Natpisi blizu desne ivice stoje levo od tačke. Prvo se red spusti a tačke rasporede
  (zajedno), tek onda se ime i sati lagano pojave. Natpisi su sitni (ime 1.3vh, sati 1.15vh).
  Zatamnjenje dna ekrana se tada skloni, da ne prekriva tačke.
- Magla koja prati kursor: možda kasnije, Vuk razmišlja.
- Doba dana (noću dublje plavo, uveče toplije): ideja za kasnije.
- Brojevi u pozadini (broj igara, sati): odbijeno.

## Grafika

- Pozadina: Steam `library_hero_2x.jpg` (3840x1240) sa Steam servera, iste verzije
  kao lokalna slika, skine se jednom i čuva na disku. Ako ne može, koristi se
  lokalna slika iz Steam keša.
- Omoti i logo iz lokalnog Steam keša.
- Pozadina je samo glavna slika (hero). Smenjivanje više slika je uklonjeno jer su
  slike sa prodavnice nasumične. Ako se ikad vrati, prelaz je samo lagani fade
  (korisnik je AFK), ne animacija kao pri skrolovanju.
- AI upscale (Real-ESRGAN) je opcija za kasnije, ako 2x pozadine ne budu dovoljno oštre na 4K.

## Animacije

Sve animacije koriste iste šablone, definisane na jednom mestu
(`ui/src/lib/motion.ts`). Nema odskakanja (bounce) ni preterivanja.

| Šablon    | Trajanje | Kriva                 | Za šta                                      |
| --------- | -------- | --------------------- | ------------------------------------------- |
| Scena     | 650 ms   | brz početak, nežan kraj | Zamena pozadine, prelaz između ekrana     |
| Element   | 280 ms   | brz početak, nežan kraj | Izbor igre, skrol reda, naslov            |
| Klizanje  | 450 ms   | odlučan početak, mekano sletanje (quart) | Pomeranje igre u redu i susedi koji se sklanjaju |
| Pritisak  | 380 ms   | odlučan početak, mekano vraćanje | Dodavanje i uklanjanje igre |
| Svetlucanje | 4 s    | blag početak i kraj   | Svetlucanje tačaka igara (svaka 0,7x do 1,6x) |
| Mikro     | 160 ms   | brz početak, nežan kraj | Boja okvira, zatamnjenje                  |
| Odsjaj    | 1800 ms  | blag početak i kraj   | Odsjaj preko igre kad se izabere, paljenje tačke nove igre |
| Pan       | 30 s     | kreće odmah, usporava pred kraj | Spori pomak pozadine levo-desno   |
| Tema      | 40 s     | blag početak i kraj   | Plutanje svetala u avalon temi (sporija svetla 1,3x i 1,6x), tačke igara 0,5x do 1x |

- Zamena pozadine između igara: u prelazu učestvuju samo slike igara. Nova slika
  se pojavljuje preko stare, a stara ostaje puna ispod dok nova potpuno ne stigne,
  pa se tema i tačke ne vide ni kad se brzo skroluje. Najviše tri slike odjednom.
  Pozadina prati izbor tek posle kratke pauze (180 ms), da brzo skrolovanje ne
  pokreće zamenu za svaku igru usput. Slika se počne pripremati već posle 60 ms mirovanja, a sve
  pozadine iz reda se unapred učitaju, pa zamena kreće odmah kad se stane.
- Zamena pozadine: stara pozadina blago klizi udesno uz mali zoom i nestaje,
  nova dolazi sa leve strane i smiruje se iz blagog zooma. Uvek u istom smeru,
  bez obzira da li se ide levo ili desno, jer i pan ide sa leva na desno.
- Pan pozadine kreće odmah čim se igra izabere.
- Skrol kroz igre je kratak i "snappy". Izabrana igra stoji levo, red klizi ispod nje.
- Izabrana igra se blago uveća (bez odskoka) i preko nje pređe odsjaj.
- Naslov izabrane igre ulazi odozdo.
- Prelaz između početnog ekrana i "Add games": ekran koji odlazi nestaje uz blago
  smanjenje, ekran koji dolazi se pojavljuje iz blagog uvećanja.
- Animacije moraju biti glatke i na 60 Hz: animiraju se samo pomeranje, veličina i
  providnost (rade na grafičkoj), a nova pozadina se prvo potpuno učita pa tek
  onda kreće prelaz.
