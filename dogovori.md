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

## Licenca i prodaja

- (Vuk, 2026-12-22) Kod je otvoren pod **GPL-3.0** (`LICENSE`). Ime avalon, logo i ime mandiclab su zadržani i nisu deo licence:
  ko deli izmenjen avalon, daje mu svoje ime i logo.
- avalon se prodaje na **Steamu**, kao podrška; na GitHubu je besplatan, instaleri su u Releases.
- Tuđ kod ulazi samo uz saglasnost da Vuk sme i da ga prodaje (`CONTRIBUTING.md`, kvačica u svakom pull requestu).
- **README** redom: Buy on Steam (dok strane nema, „Coming to Steam”), Ko-fi, GitHub Sponsors, pa običan README.
- **Sajt**: prvo dugme Buy on Steam, drugo Download na GitHubu.
- Steam izdanje nigde ne upućuje na GitHub ni na Ko-fi.

## Pravila rada

- Kod je inženjerski čist, jasan, skalabilan i optimizovan.
- Sve se prvo predloži, pa tek onda radi. Bez pisanja pa brisanja.
- Svaka promena dizajna ili ponašanja se upiše u ovaj fajl.
- **Svaka animacija mora da radi glatko na 60 Hz** (animiraju se samo pomeranje,
  veličina i providnost) **i da bude nežna, lepa, prefinjena i premium.** Bez
  naglih pokreta i bez odskoka. Ovo važi za sve što se ikad doda.
- **Svaka gotova promena se odmah commituje**, jedan commit za jednu stvar, da se ništa
  ne izgubi i da svaki korak može da se vrati. Nikad se ne skuplja necommitovan rad
  između verzija. **Push na GitHub samo kad Vuk kaže.**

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

- Na početku nema igara na početnom redu. Igra se stavlja na red iz **Library**: opcije
  igre > **Add to home** (ide na kraj reda); ako je već na redu, tu je **Remove from home**.
  Pločica **+** na kraju reda (desno od igara) otvara Library u **Add modu** (naslov "Add
  games"): **A** stavlja igru na red ili je skida (Add / Remove), umesto da otvori njenu stranu.
  Olovka (Edit library) je izbačena (Vuk, 2026-12-09).
- U Library igre koje su na početnom redu imaju u gornjem desnom uglu **punu kućicu iz dve strane** (Vuk, 2026-12-29:
  stara, izrezana iz belog kvadrata, bila je „zastarela"): leva strana je bela, desna u senci, kao na avalonovoj ikonici.
  Nema kvadrata, stoji pravo na omotu, sa mekom senkom iza sebe da se vidi i na belom. Kad se igra stavi na red, kućica se
  podigne na svoje mesto i rasklopi desnu stranu; kad se skloni, ta strana se sklopi dok kućica nestaje, a omot se nežno
  utisne i vrati, kao pritisnuto dugme. Štikla (igra je na shelfu koji se puni) je puna, bela, na istom mestu i u istoj senci.
- Library prikazuje sve igre koje poseduješ na Steamu, i neinstalirane. Spisak se čita sa
  diska (Steam keš i `appinfo`, stari i novi oblik), bez prijave i bez API ključa.
  Steam neke igre vodi duplo pod istim imenom (GTA III, Vice City, San Andreas): kopija koja
  nije instalirana i nikad nije igrana ne prikazuje se nigde, ni u Library ni u svemiru (Vuk, 2026-12-15).
  Napomena: na računaru sa više Steam naloga vide se igre sa svih naloga.
- Sve igre su u boji i iste veličine. Uvećana je samo igra pod kursorom (i svetlo na njoj). Neinstalirane igre više nisu zatamnjene, sve su u punim bojama (da li je igra
  instalirana kaže njena strana i natpis u Library) (Vuk, 2026-12-10). Na omotima nema drugih oznaka, osim dok se igra skida (instalacija ili update):
  tanka bela crta pri dnu omota pokazuje koliko je skinuto. Kad se skine, crta nestane, a
  igra postane instalirana.
- Skrolovanje u Library je jedno neprekidno klizanje koje prati kursor, i kad se brzo ide
  gore-dole. Klizi sama grafička kartica (pomera se ceo list, ništa se ne crta ponovo), pa ne čeka ostatak avalona
  (2026-12-15).
- U Library gore stoji ime izabrane igre i njen status: "Installed" ili "Not installed".
- **A** na neinstaliranoj igri na početnom ekranu otvara Steamov prozor za instalaciju.
- **Pokretanje igre (kao na konzoli):** **A** na instaliranoj igri (sa reda ili iz Library):
  ekran brzo nestane i ostane samo svemir, dole piše **"starting game"** i posle njega tri
  tačke koje se pune jedna po jedna pa ukrug, a planeta te igre za 0,9 s zasija mnogo jače
  od svih ostalih (široka meka svetlost u njenoj boji). Uz to sija i "svetionik": svetlost
  merena na ekranu (do petine visine ekrana), pa se i najmanja planeta jasno vidi; polako
  diše dok igra kreće.
  avalon stoji ispred svega (i Steamovih prozora tipa "Launching..." i launchera igre) i živi (animacija ne staje) dok se u
  prozoru igre stvarno nešto ne vidi: prozor preko celog ekrana koji odgovara i u kom je slika, a ne jedna boja. Dok je crn ili
  zamrznut, čeka se (ako odgovara a slika se ne vidi spolja, najviše 8 s). Manji prozor (igra u prozoru, ili launcher
  na kom treba nešto kliknuti) se pusti napred tek ako stoji 10 s a ništa veće ne dođe. Ako se launcher zatvori a igra
  tek dolazi, opet piše "starting game". Ako se za 30 s ne nađe nikakav prozor, avalon se svejedno skloni; ako
  Steam javi da ništa više ne radi, vrati se na početni ekran. Kad je igra tu, avalon joj da fokus i **sakrije se** (sakriven
  ne troši ništa) (Vuk, 2026-12-16). Nema vremenskog ograničenja: čeka koliko god igra
  treba. Kad se igra ugasi, avalon se sam vrati napred, na početni ekran. **B** dok piše
  "starting game" prestaje da čeka ispred svega, ali avalon i dalje prati igru: ako se ipak
  upali, skloni se, i vrati se kad se ugasi (Vuk, 2026-12-14).
  Igre koje idu preko svog launchera (EA, Ubisoft...) Steam prijavi pod imenom launchera: zato
  se računa svaka nova igra koju Steam javi, launcherovi prozori se preskaču, a igra traje dok
  radi program njenog prozora (Vuk, 2026-12-14).
- **Steam prijatelji i Steam ključ su izbačeni** (Vuk, 2026-12-22): nema ekrana Friends, mesta za ključ ni broja prijatelja gore desno.
  Ključ sačuvan u ranijoj verziji avalon obriše sa diska. Prijatelji mogu da se vrate samo kao addon.
- **Naš overlay:** dok se igra igra (avalon sakriven), **glavno dugme** (Xbox, PS, Steam) otvara avalonov providan
  prozor preko igre: igra se zatamni, a sleva uklizi panel sa satom, logom igre, koliko se igra
  ova sesija i achievementima (x / y i tri najnovija). Pored sata su
  baterije svih povezanih džojstika. Dole: **Back to game**, **Volume** (jačina celog računara, levo/desno), **Pause game** /
  **Resume game** i **Mouse and keyboard** (vidi ispod), **Go to avalon** (igra ostaje upaljena) i **Quit game** (prvo pita "Are you sure?"; igra još može da pita za čuvanje) (Vuk, 2026-12-23). **B** ili opet
  glavno dugme vraća u igru. Ništa se ne ubacuje u igru (anti-cheat nema na šta da se buni), pa
  radi preko igara u prozoru i borderless fullscreenu, a preko pravog exclusive fullscreena ne
  može. Igra i dalje čuje kontroler dok je overlay otvoren (većina igara se pauzira ili ne
  sluša kad izgubi fokus) (Vuk, 2026-12-14).
- **Igra u punom ekranu ostaje u njemu** (Vuk, 2026-12-23): neke igre (RDR2) ispadnu iz punog ekrana čim overlay dođe napred i
  ostanu u malom prozoru. Zato avalon zapamti kako je igra stajala, pa ako je posle Back to game manja, vrati je: prozoru da
  staru veličinu, a igri koja je imala svoju rezoluciju ekrana pošalje Alt+Enter (`src-tauri/src/stood.rs`). Igru koja se sama
  snađe, i onu koja je i bila u prozoru, ne dira.
- **Pauziranje igre** (Vuk, 2026-12-23): Pause game u overlayu zaustavi igru u mestu (Windows joj ne daje procesor, u igru se
  ništa ne ubacuje); nastavi se na Resume game, na povratak u igru, na Quit i kad se avalon zatvori ili padne. Ostaje
  pauzirana i kad se ode u avalon. Ne nudi se za igre koje se po Steamovoj strani igraju preko mreže (online, LAN, MMO, VAC,
  ili samo piše "multi-player"), ni kad u folderu igre stoji anti-cheat, ni kad se to ne zna. Igra za dvoje na istom ekranu sme.
- **Kursor i tastatura svuda** (Vuk, 2026-12-23): preko igrinog launchera i prozora koje avalon otvori u Steamu (instalacija,
  Properties, provera fajlova) džojstik je sam od sebe miš; preko igre se to pali u overlayu (Mouse and keyboard). Levi stik
  ili prst na touchpadu pomera, A ili pritisnut touchpad je klik (drži se za prevlačenje), X desni klik, desni stik skroluje,
  krstić su strelice, B je Escape, Y otvara avalonovu tastaturu koja piše u ono što je napred (igra ne gubi fokus). Kursor je
  avalonov biser i na Windowsu zameni sistemsku strelicu tek kad se džojstik pomeri, a vrati je čim posao prestane. Na
  Linuxu i Macu ostaje sistemski kursor. Miš ne beži na drugi ekran. Iz Steamovog prozora glavno dugme vraća u avalon.
  Kroz prozore pokrenute kao administrator ne može (Windows ne da). Touchpad pomera i kursor u avalonovom browseru.
- **Touchpad kao na laptopu** (Vuk, 2026-12-23), u browseru i svuda gde je džojstik miš: kratak dodir je klik, a dva prsta
  skroluju (ono što je pod prstima ide sa njima, i nastavi malo kad se puste; prst ga zaustavi). Prst koji se samo spusti ne
  pomera kursor dok ne krene, da klik ne sklizne sa onog na čemu je. Pritisnut touchpad i dalje je klik i prevlačenje.
- **Kursor ubrzava kao na Windowsu** (Vuk, 2026-12-28): sporo pomeren prst vodi ga oko tri puta manje nego ranije, da se pogodi i sitno, a što
  brže ide, to dalje nosi, pa jedan brz potez pređe ceo ekran. Isto u celom avalonu, u browseru i preko launchera. Važi samo za kursor: slika
  koja se vuče, svemir i traka filma idu za prstom tačno koliko i on (`touch.rs`: FINE, FAR, SLOW, FAST).
- **Dva prsta prepoznaju kuda se hoće** (Vuk, 2026-12-24: bilo je „previse agresivno", a prsti idu dijagonalno zbog načina držanja):
  posle milimetar i po puta avalon odluči da li se ide gore i dole (sve do 46° od uspravnog), levo i desno (od 64°) ili na obe strane
  (između), i drži se toga dok ruka jasno ne skrene. Skroluje više nego dvaput sporije, a pušteno klizi kraće i ima gornju granicu brzine.
  Kad se touchpad pritisne, prst se zakotrlja: to pomeranje se poništi, a prevlači se tek kad prst zaista krene.
- **Touchpad svuda** (Vuk, 2026-12-25: „da touchpad radi svuda po avalonu, dodaj gde nema podrške"): isti biser kao u browseru na svakom ekranu,
  u svakom meniju i u meniju preko igre. Na čemu je, to je izabrano; dodir ili pritisak je A, a van otvorenog menija ga zatvara.
  - **Touchpad spava dok se ne pritisne** (Vuk, 2026-12-28: da ne može „samo da se pipne i da se aktivira slučajno”): dodir ne radi ništa, a prvi
    pritisak ga samo probudi i pokaže biser, ne klikne. Posle toga radi na dodir, i kad se u međuvremenu koriste dugmići. Zaspi kad se ode na
    drugo mesto (drugi ekran avalona, sajt, film, igra, launcher) dugmićima; ako se tamo otišlo samim touchpadom, ostaje budan. Meniji, opcije,
    tastatura i strana igre su isto mesto. Svaki džojstik se budi za sebe, telefon je uvek budan, a Steam kontroler ne javlja pritisak pa radi na
    dodir (`crates/avalon-pads/src/wake.rs`).
  - **Gde je uvek aktivan, bira se** (Vuk, 2026-12-29: „u browser da bude uvek aktivan ili posebno u podešavanjima za touchpad da se bira gde je uvek
    aktivan a gde posebno”): Settings > Controls > **Touchpad always on** ulazi u spisak mesta, i svako se pali i gasi: avalon (svi ekrani, meniji i meni
    preko igre), Browser (stranice i ekran browsera), Films (filmovi i serije) i Launchers (gde je džojstik miš). U početku je upaljen samo Browser. Gde je
    uvek aktivan radi od prvog dodira i pritisak je odmah klik, a biser se ne pojavi dok se ne dodirne; na ostalim mestima se budi pritiskom, kao gore.
  - **Biser dođe tamo gde je izabrano**, a kad se skloni, prvi dodir ga samo pokaže, jer ruke leže na touchpadu. Skloni se posle 3,5 sekundi ili čim
    isti džojstik krene dugmićima. Pritisak budnog touchpada bez bisera je A na izabranom. Prelazak prstom preko nečega nikad ne pomera ekran.
  - **Dva prsta nose ono što je pod njima**, sa mekim zaustavljanjem na kraju; kad stanu, izabere se ono pod biserom. Na Home vode red levo i desno,
    a gore i dole menjaju policu; sa pločice Home i malih pločica dole je feed, gore svemir. Na stranici igre vode do dela ispod i nazad.
  - **Klizači** (jačina, boja lampice) se hvataju: dodir postavi, pritisak drži dok prst vuče. Tabovi, boje, okviri i sezone se dodiruju pravo.
    Kategorija u Settings se menja tek kad prst na njoj malo zastane, da se na putu do redova ne promeni.
  - **Gde nema šta da se bira, prst nosi sliku:** u svemiru pomera, a dva prsta okreću; screenshotovi, uputstva, novosti i karte se listaju
    prevlačenjem, a u uputstvu dodir približi stranicu pa je prst pomera.
  - **Tastatura:** prst dođe na slovo i dodir ga napiše, a predlog iznad se otvara isto tako. Ono što se nosi (igra, polica, pločica u levom meniju) ide pod biser.
  - **Svaki džojstik ima svoj biser**, sa rubom svoje boje kad ih igra više, i vodi svoj okvir.
- **Store:** kocka Store (ispod Library) otvara Steamov **Big Picture** pa u njemu store
  (`steam://open/bigpicture`, pa `steam://store`). Prijava, kupovina, wishlist i instalacija su
  Steamovi. Kad se Big Picture pojavi, avalon se sakrije; kad se Big Picture zatvori, avalon se
  sam vrati napred. Ako se Big Picture ne pojavi za 25 s, avalon ostaje gde je (Vuk, 2026-12-14).
  **X** (Space) na kocki Store otvara wishlist u avalonu, a na kocki Library trofeje; dok je kocka izabrana, to piše
  **ispod** njenog imena, ne pored njega („X Wishlist", „X Trophies") (Vuk, 2026-12-24).
- Red na početnom ekranu: **kocke**, pločica Home (kućica), igre, **+**.
- **Kocke** (Vuk, 2026-12-23: velika pločica sa malim simbolom je "glupo", neka se "redjaju kao kocke"): sve što je levo od Home su mali
  kvadrati u dva reda, zajedno visoki kao omot (kocka 14,2vh, razmak 1,6vh, ikonica 6,8vh). Sleva: Settings (dva klizača sa kvadratnim
  dugmićima) dole, pa **Media** (dve note kojima je greda filmska klapa) iznad **Browser** (globus), pa **Library** (4 kvadrata) iznad **Store** (radnja
  sa tendom i roletnom), pa Home. Uz Home stoji ono što je za igre, a Settings je skroz na kraju. Mesto iznad Settings je prazno;
  ko hoće, u Settings > Home and Library > **Trophies on Home** (isključen, Vuk 2026-12-23: "nek bude toggle ali default na off") tu dobije kocku
  **Trophies** (pehar sa dve drške, kome blesne ivica), a ništa drugo se ne pomera.
  **Dok je kursor na Home vide se i sve kocke** (Vuk, 2026-12-25: "sada se oseca neka teskoba"): kocke, Home i igre stoje zajedno na
  ekranu, a red klizi tek kad se krene na igre. Između kocki i Home se ništa ne pomera, ni red ni feed ispod njega.
  Kursor: gore i dole menja red, desno iz poslednje kolone je Home, a levo sa Home vraća u onaj red kocki iz kog se izašlo. Levo iz gornjeg
  reda na prazno mesto ide na Settings. **Gore** iz gornjeg reda (i sa Settings) vodi u svemir, kao sa Home.
  Izabrana kocka malo poraste (1,08) i obasja se kao i omoti. Dok je kursor na igrama, sa leve strane viri samo ivica pločice Home.
- **Boja kartica** (Vuk, 2026-12-24: sivo zatamnjeno staklo mu je "nedorečeno", hoće "da su kartice tako jako plave poput pozadine"): sve što
  nekuda vodi (Home, +, kocke, i početna strana Media) obojeno je jakom bojom teme koja je tada izabrana: gore levo svetlija, dole dublja.
  Svaka tema ima svoje dve boje (`tile` u `themes.ts`), a Noir je siva jer je i pozadina siva. Zakačene aplikacije ostaju u svojim bojama,
  a prazna kutija na polici sa svojom temom ostaje kakva je.
- **Zakačeno na Home** (Vuk, 2026-12-23: da se "pinuje onda na home tipa youtube youtube music ili tako nesto, kao mozda i continue za gledanje
  serije, ali sve opcionalno naravno"): u početku nema ničega. U Browseru (opcije na aplikaciji) i u Media (opcije na seriji) stoji
  **Pin to home**, odnosno Unpin from home. Zakačeno stoji odmah levo od Home, između njega i kocki avalona: aplikacija je kocka u svojim bojama
  sa svojim znakom, a serija dupla kocka sa slikom epizode na kojoj se nastavlja, znakom play i linijom dokle je gledana. Iznad piše
  ime, za seriju i epizoda ("Dark · S1 E3"). Mesta ima za četiri kocke (serija zauzima dve); kad je puno, avalon pita šta da se skloni.
  **A** otvara aplikaciju, odnosno odmah pušta epizodu; opcije na kocki su **All episodes** (serija) i Unpin from home.
  Serija koje više nema u fasciklama se ne vidi i ne zauzima mesto. `pins.svelte.ts`; ulazi u backup.
- Addoni nemaju svoju kocku ni traku u View meniju: imaju svoju kategoriju (tab) **Addons** u
  Settings, sa slagalicom, a u njoj je sam addon manager; levo sa prekidača ili **B** vraća na
  kategorije (Vuk, 2026-12-14).
- Naslov ekrana Settings ima levo od imena istu ikonicu kao njegova kocka
  na početnom redu (Vuk, 2026-12-10). Isto važi za Media, Browser i Shelves. Ikonica je 5,6vh a ime 4,4vh, da se
  čitaju sa kauča (Vuk, 2026-12-21: bilo je premalo, pogotovo na TV-u); `ScreenTitle.svelte`.
- **Strana igre** (nova, odobrena: Vuk, 2026-12-15): **A** na igri (na redu ili u Library) otvara njenu
  stranu, u dva nivoa. Tekst je na engleskom. Nisu odobreni i nema ih: pokretanje držanjem A,
  muzički plejer addona na strani, red o PS2 memorijskoj kartici.
  - **Prvi nivo** je samo ono što treba da bi se igralo: pozadina igre preko celog ekrana, dole levo
    omot (36vh, malo veći od pločice na redu), desno od njega logo igre (bez logoa ime), studio,
    godina i žanr, veliko belo **Play** i pored njega kvadratno dugme sa tri crte (opcije), a ispod
    "Last played 2 days ago · Saved to Steam Cloud", pa red sa **dva nacrtana džojstika** (Vuk, 2026-12-24: "kada se uđe u karticu igrice stavi koliko je
    podržano na kom kontroleru"): Xbox (Full support, Partial support) i PlayStation (DualSense supported, ili DualShock 4, sa "by cable only" kad ne može
    Bluetooth-om). Kad Steamova strana nešto ne navodi, tako i piše (Not listed on Steam), jer ume da radi i bez toga. Dole desno tri velike tanke brojke: sati ukupno,
    sati u poslednje dve nedelje i achievementi u prstenu koji se puni (sa svima je u njemu pehar).
    Skoro crn logo (Counter-Strike 2, Forza) dobije tanku svetlu ivicu, da se vidi na tamnom.
  - **Stanja**, raspored je uvek isti: neinstalirana ima **Install** i "Not installed · Opens Steam to
    install"; pokrenuta **Resume** (vraća u igru) i "Running · 1 h 12 min this session"; dok se skida
    "Downloading 43%"; nikad igrana "Not played yet", bez brojki.
  - **Komande:** levo/desno Play i opcije, **LB/RB** prethodna i sledeća igra istog reda (red ispod
    prati, pa **B** vraća na igru na kojoj se stalo), **D-pad dole** drugi nivo, **B** nazad.
  - **Drugi nivo:** pozadina se zamagli kao mat staklo (slika zamućena jednom unapred, menja se samo
    providnost), omot se smanji u gornji levi ugao pored imena, a ispod su redovi: **Achievements**
    ("34 of 50 · 68%"; najnoviji prvi, pa zaključani; retki, ispod 10% igrača, imaju tanku belu
    unutrašnju ivicu; ispod reda piše ime, opis, datum i procent igrača izabranog; opcije
    otvaraju mali meni ispod reda, na mestu ostalih redova: levo **Show** (All, Unlocked, Locked, sa
    brojem), desno **Sort by** (Newest, Rarest, Most common, A to Z); A bira i red se odmah promeni, a
    meni ostaje dok se ne zatvori sa B; izbor važi i na drugim igrama dok je avalon upaljen, a pored
    broja piše šta se gleda (Vuk, 2026-12-15)), **Screenshots** (tvoje Steam slike; A otvara
    sliku preko celog ekrana, levo/desno dalje), **Manual** (uputstvo igre, opisano niže), **About** (kratak opis, Developer, Released,
    Xbox controller, DualSense, DualShock 4, On disk, Updated, Patch notes; A otvara tekst poslednjeg patcha). Prazan red se ne prikazuje.
    Gore/dole menja red, levo/desno ide kroz njega, gore sa prvog ili **B** vraća na prvi nivo.
  - **Sa screenshota na screenshot** (Vuk, 2026-12-27: „ide slika pa ide do crnog pa od crnog do druge slike, bas smeta za oči"): kao objektiv. Slika
    izađe iz fokusa, njene boje se pretope u boje sledeće, pa se ta izoštri. Nikad kroz crno: meka slika se pravi od Steamove male
    kopije, pa je tu odmah. Kad se lista brzo, teku samo boje, a izoštri se ona na kojoj se stane. Isto i kad se otvore iz feeda.
    Slika drugog oblika (4:3) ima sa strane svoje zamućene boje umesto crnih traka.
  - **Opcije na strani:** Quit game (samo dok igra radi, pita "Are you sure?", pa zatvori igru kao X na
    prozoru), Change artwork, Rename, Manual (ili "Add a manual" ako ga igra nema), Move (na redu i na shelfu u Library), Hide game, Properties in Steam,
    Verify files, Uninstall (poslednja tri otvaraju Steam). Za Move i Hide se strana prvo zatvori.
  - **Change artwork:** Cover, Background ili Logo. Svaki otvara mrežu slika (Vuk, 2026-12-23): prvo mesto je "From this
    computer", a ostalo su slike koje su igrači napravili, sa **SteamGridDB**-a (samo mirne, bez nsfw, u obliku koji avalon koristi).
    A je odmah stavlja na igru, Options menja ključ. Ključ je besplatan sa njihovog sajta: upisuje se tu ili u Settings > Home and Library
    (SteamGridDB key), proverava se odmah, čuva samo na ovom računaru (nije u backup-u ni u izveštaju o greškama) i tamo se i briše.
    Bez ključa na drugom mestu stoji "From SteamGridDB, with a free key". Sa ovog računara: avalon pravi svoju kopiju
    (`artwork` u njegovom folderu), važi svuda u avalonu, a Steamove slike se ne diraju. "Use Steam's
    own" vraća Steamove.
  - **Rename** (Vuk, 2026-12-28: imena na Steamu nisu ujednačena, „negde je Grand Theft Auto: a neki bez dvotačke"): otvara avalonovu
    tastaturu sa imenom koje igra sada ima. Novo ime važi svuda u avalonu (Home, Library, pretraga, feed, svemir, trofeji, overlay, telefon) i po njemu
    se igra ređa po azbuci; Steam za njega ne zna, a ulazi u backup. "Use Steam's own" (samo kad je ime promenjeno) ili prazno polje vraća
    Steamovo. Logo je slika i ne menja se. Folder igre u Game Music ostaje po Steamovom imenu, da pesme ne nestanu.
  - **Manual** (Vuk, 2026-12-16: da se uputstvo igre čita u avalonu i lista kao sveska): knjižica sa
    omotom igre u drugom nivou; A je otvori preko zamagljene pozadine, bez sata i profila.
    - Levo/desno lista **list po list**: papir se savija kao pravi, sa senkom i debljinom listova, a
      više listova može da leti odjednom kad se brzo lista. Dole levo piše "6 / 40".
      Levi analog vuče list kao ruka: s desna na levo dolazi sledeća strana. D-pad i strelice
      pokazuju kuda se ide: desno je sledeća (Vuk, 2026-12-16).
    - **A** (Look closer) uveća dvaput. **RT** uvećava i **LT** umanjuje postepeno, od cele sveske do tri puta
      (tastatura: + i -); LT do kraja vraća celu svesku. Strana se ponovo iscrta da slova budu oštra.
    - Uvećano: levi analog slobodno vozi pogled, malo nagnut sporije. D-pad (i strelice) radi isto: tap pomeri
      malo, držanje klizi bez prestanka. LB/RB lista i uvećano, a **pogled ostaje gde je bio** (Vuk, 2026-12-16).
      Na ivici se oseti jedan mek udarac, i ponovo tek kad se od nje odmakne; **B** vraća celu stranu, pa zatvara.
    - Zvuk okretanja lista je jedan šum papira, ne dva (Vuk, 2026-12-16).
    - Ostaje otvoreno na istoj strani i kad se iz avalona izađe pa vrati (Vuk, 2026-12-16).
    - Dve strane skenirane zajedno se podele na pola, pa korice, unutrašnjost i zadnja strana budu
      na svom mestu. Ako je prva strana prazna, na koricama je omot igre.
    - Uputstvo je sa javne Steamove strane (`store.steampowered.com/manual/<broj igre>`), bez ključa i
      prijave. Imaju ga uglavnom starije igre. Skine se kad se prvi put otvori i ostaje na disku.
      Važi i uputstvo starije verzije spojene sa igrom (GTA San Andreas za Definitive Edition).
    - **Svoje uputstvo:** opcije > Manual > "Choose your own", jedan PDF ili slike strana (redom po
      imenu). avalon pravi svoju kopiju (`manuals` u njegovom folderu) i ono ide ispred Steamovog;
      "Remove your own" ga skloni.
    - PDF čita pdf.js (Mozilla, Apache 2.0), u svojim nitima, da listanje nikad ne čeka na njega.
  - **Odakle su podaci:** sati, dve nedelje, achievementi, slike ekrana, veličina i cloud sa diska
    (Steamovi fajlovi); opis, godina, žanr, kontroler i patch notes sa javnih Steamovih strana, bez
    ključa i prijave, i čuvaju se na disku. Bez interneta se prikaže ono što postoji.
  - Dok je strana otvorena, njena igra je izabrana (svira njena muzika). Sat i profil su gore desno
    i na strani igre.
- **Muzički plejer** (Vuk, 2026-12-10): avalon ima svoj plejer, a muziku u njega ubacuju Game Music, svoja muzika iz
  Medije ili neki addon (media API, ADDONS.md). Pokazuje kvadratni omot pesme: slika iz metapodataka pesme; bez nje, i za theme
  song, zamućena velika slika igre sa logom igre preko (logo je isečen do svog crteža, bez praznog ruba, pa je svaki što veći); bez
  ičega, nota. **Gramofona nema nigde** (Vuk, 2026-12-24: "koliko puta sam rekao da želim da ga nema, a ni traga o njemu"): ni ploče, ni ručice, ni
  njihovih animacija. Novi omot se pretopi preko starog, bez crnog između (Vuk, 2026-12-10). Kod preskoka (LB/RB) se stara pesma stiša
  dok se nova pojačava; do tada plejer pokazuje da svira. Na umetnosti igre gornji deo ekrana je blago zatamnjen, da se
  omot gore levo i profil gore desno vide i na svetlim slikama (Vuk, 2026-12-10). To ima svoje vreme, ne zavisi od muzike. Gore levo (Home, strana
  igre) stoji omot (12vh), bez pina, ali **samo za muziku igara i addona**: svoja pesma sa računara je samo u levom meniju (Vuk, 2026-12-27). Za muziku igara: kad muzika krene, nežno se pojavi (izbledi i spusti se); kad prestane, nestane isto tako.
  Nova pesma ga na 4 s otvori sa naslovom; theme pesma piše samo "Theme song" i ime igre.
  **Plejer na Home po izboru** (Vuk, 2026-12-28: „da player može da se pinuje i bude na home screen kada se nešto pušta", „samo album art, ime pesme,
  izvođač"): na istom mestu gore levo, samo na Home i samo dok nešto svira, stoje slika, ime i izvođač.
  **Muzika igara se kači posebno** (Vuk, 2026-12-29: „da mi bude pinovan kada pušta YouTube i muziku sa kompa, a neću kada pušta muziku iz igre”):
  u Settings > Home and Library > **Player on Home**, svaka sa svojim prekidačem: **Your music and sites** i **Game Music** (i muzika addona); oba su u početku
  isključena. Kućica u levom meniju kači ono što je na kartici. Dok muzika igre nije zakačena, omot se ponaša kao pre (Corner player).
  **Traka i dugmad** (Vuk, 2026-12-29: „seek bar da se vidi koliko pesma traje i play/pause back i forward i dugmići koji to rade, tipa LB i RB, ali ako
  se drži onda se premotava trenutna pesma”): zakačen, pod imenom ima jedan red po sredini, a ispod njega, u dnu omota, tanku liniju sa vremenima (Vuk, 2026-12-29: „da im zameniš mesta samo”): **LB** prethodna, **Y** pauza i pusti, **RB** sledeća. Gore je znak šta
  radi, a **dugme je ispod njega** (Vuk, 2026-12-29: „ne sviđa mi se da ikonica bude pored, bolje ispod”); **sve je pored omota i u njegovoj visini** (Vuk, 2026-12-29: „nisam mislio seek bar skroz
  ispod nego ispod naslova i album naziva, u visini slike sve da bude”). Znakovi su veći („sitni su ovi simboli”), pa je zakačen omot malo viši, 14vh.
  **Od 2026-12-29 se vide samo znakovi, bez dugmadi gamepada** (Vuk: „da ima simboli play, pause i ostalo, samo da nemaju ikonice za kontrole na gamepadu, i onda
  normalne animacije kada se klikne, i da je to iznad seek bara”): naslov, album, znakovi, traka u dnu omota. Na pritisak prethodna / sledeća krene malo na svoju
  stranu i vrati se, pauza se pretopi u play i nazad, a dok se LB ili RB drži, njegov znak je veći. Bez prethodne ili sledeće znak je bleđi.
  LB ili RB držan (preko 0,35 s) premotava pesmu, a kad se pusti, odatle svira. Važi na celom Home i na karticama
  feeda, gde LB i RB ranije nisu radili ništa; u igri, meniju i ostalim ekranima rade što i pre. Y zakačenog plejera se odnosi na ono što piše na njemu.
  Ništa se na njemu ne bira kursorom. Kad se pauzira, ostane 30 s (da može opet da se pusti) pa nestane. Kači se **kućicom u kartici plejera** u levom meniju (puna kućica: zakačen)
  ili u Settings. Na strani igre sve ostaje kako je bilo. Kod: `MiniPlayer.svelte`.
  Kad nije zakačen, levo od omota se na 4 s pojavi **Y** sa natpisom šta radi (Continue, pa Pause / Play),
  kad krene pesma i kad se pritisne Y, pa se skloni; samo izbledi i nestane na svom mestu.
  **Y** (C na tastaturi) bilo gde: muzika nastavlja gde god da odeš; Y opet pauzira, pa
  opet nastavlja. Zakačena muzika se pušta tek kad je pauzirana i izabere se druga igra.
  **View** (M) otvara levi meni, a u njemu je **jedna kartica plejera** za sve što je otvoreno (Vuk, 2026-12-24: "to treba da bude
  sve zajedno, možda na LB i RB da se šalta ako ima više stvari otvorenih", "da bude što univerzalniji"): svoja muzika, Game Music
  (ili addon), sajt u pozadini, i ono što je ispred (film, epizoda, stranica). Gore su njihovi znaci (sajt ima svoj, isti beli znak kao u kockicama; Vuk, 2026-12-24), izabrani sa imenom, a
  LB i RB ih menjaju; kad je otvoren samo jedan, LB i RB su prethodna i sledeća pesma. Ispod su slika, naslov, linija sa vremenima (**po njoj se premotava**, vidi ispod) i
  dugmad (X zatvara sajt ili film, prethodna, pusti, sledeća, kućica za Home), pa **jačina samo onoga što je na kartici** (Vuk, 2026-12-24: „da može njen zvuk da se
  šteluje a ne ceo avalonov"): levo i desno po 20. deo (vidi „Jačina ide ravnomerno”), jedan red iznad jačine celog računara. Za sajt je to njegova sopstvena jačina, pa što se na YouTube Music
  stiša na pola, odavde se pojača do kraja, i ostane tako za sledeće pesme; za muziku je to jačina plejera iz Settings, za film jačina filma. A na slici otvara to gde se vidi celo. **Svira samo jedan:** ko krene, ostale
  pauzira, i svako posle nastavi gde je stao; svoja muzika čuva i svoj red pesama. X pušta i pauzira onog koji je na kartici, bilo
  gde u meniju; Y ostaje Continue. **Premotavanje** (Vuk, 2026-12-29: „ne može da se seekuje na seek baru”): na liniji levo i desno idu po 5 s, a
  po 10 s kad je duže od 15 minuta; kad se drži, koraci porastu, pa se i film pređe za nekoliko sekundi. Prst na touchpadu je vuče. Linija ide odmah, a
  zvuk skoči kad se stane, da sajt ne secka. Važi za sve na kartici: svoju muziku, muziku igara, sajt i film; prenos uživo nema dužinu, pa ni to. Kod: `seeking.svelte.ts`. Meni se otvara na onome što se čuje. **Slika** (Vuk, 2026-12-24): video ima
  pravougaonik kao thumbnail, a pesma kvadrat kao omot albuma. avalon to vidi po samoj slici (YouTube Music za pesmu da kvadratnu, za spot
  široku); dok slika ne stigne, muzički sajtovi su kvadrat, ostali pravougaonik. Pesma sa YouTube kanala „Topic" je kvadrat i na YouTube-u. Jačina plejera je u Settings > Audio (početno 15 od 20 koraka, da muzika iz igara bude
  diskretna; Vuk, 2026-12-15). Kod: `players.svelte.ts`, `PlayerCard.svelte`.
  **Nov plejer** (Vuk, 2026-12-24: "bataljuj player", dizajnira ga sam): prvi izgled (ceo ekran, muzička biblioteka) je sklonjen, a sa njim i motor koji ga
  pušta (equalizer, direktan izlaz, slike pesama). Sve je na grani `player`; na `main` se vraća tek uz izgled koji Vuk odobri.
  **D-pad gore** sa igre na redu plejer ne otvara (Vuk, 2026-12-10) i ne vodi nikud. Dok svira muzika iz plejera, ambijentalna muzika ćuti. Omot u uglu može da se sakrije (Corner player u Game Music); plejer u View meniju ostaje (Vuk, 2026-12-14).
- **Levi meni** (dugme View, M; radi bilo gde; iz početka 2026-12-24, Vuk: "search kao pravi search bar u punoj veličini", Home, Library, Browser "da naslažeš
  kao kockice u jednoj kategoriji, a sleep restart exit u drugoj", "boje tipa shut down da bude crvena"). Odozgo nadole (raspored: Vuk, 2026-12-24, "search na vrhu, pa ispod njega player, pa ispod playera volume"):
  - sadržaj stoji na sredini menija, isto prostora levo, desno i gore (Vuk, 2026-12-25: „hajde da probamo da bude centriran");
  - **pretraga** kao prava traka, široka koliko i meni. Na njoj su samo lupa i **Search**, bez nabrajanja šta sve traži, a tako piše i u
    praznom polju pretrage (Vuk, 2026-12-25);
  - **plejer**, jedna kartica za sve što je otvoreno (vidi **Muzički plejer**), samo dok ima šta da svira;
  - **traka jačine je na sredini svog reda** (Vuk, 2026-12-29), u plejeru i za ceo računar: iza nje je prazno onoliko koliko znak zvučnika zauzima ispred.
  - **jačina se nigde ne piše u procentima** (Vuk, 2026-12-28: „pojačaš koliko ti treba, a ne da zaokružuješ na procente”): ni ovde, ni u plejeru,
    ni u overlayu, ni u Settings, ni na telefonu. Vidi se samo traka; u Settings na nuli piše Off.
  - **jačina** celog računara, u 20 koraka (Vuk: "kao daljinski na televizoru, odmah smanjiš, pojačaš, bilo gde da si"). Na njoj je kursor kad se
    meni otvori, iako nije na vrhu, pa su levo i desno odmah tiše i glasnije;
  - **mesta kao kockice**, 4 u redu, ikonica i ime: Home, Library, Browser, Media, pa Wishlist, Trophies, Downloads, Settings. One su od tamnog
    stakla, ne u boji teme (Vuk: "ne moraju ti dugmići da budu u boji avalona");
  - **kockice su po izboru** (Vuk, 2026-12-24: "da može da se customizuje i mesto i aplikacije na njemu, a aplikacije mogu da budu i web stranice, da bude
    baš handy"): dugme opcija na kockici daje **Move**, **Add and remove**, **Remove from the menu** i, kad je nešto menjano, **As it was at first**.
    Drži se RT (Shift) i kockica se nosi, kao igra na redu. Add and remove pokaže na istom mestu sve što može da bude u meniju: mesta (i Store), aplikacije iz browsera i
    sajtove sa zvezdom, a ono što je već tu ima štiklu. A stavlja i skida, **koliko god ih treba odjednom** (Vuk, 2026-12-24: „da se ne ugasi kada se
    doda samo jedna"), B je gotovo. Nove idu redom iza kockice sa koje se krenulo, a skinuta pa vraćena ide na svoje mesto. Aplikacija i sajt imaju svoj znak, beo na staklu kao i ostali (i ikonica koju
    sajt sam ima pretvori se u beo znak, `PlainIcon.svelte`). Isto se
    dodaje i sa početne strane browsera, u opcijama aplikacije ili sajta (**Add to the View menu**). Iz menija preko stranice drugi sajt se otvara na tom
    istom mestu, preko filma film se napusti. Koliko god da ih je: kad ne stanu, redovi klize za kursorom. Kod: `menuCubes.svelte.ts`, ide i u backup;
  - u dnu, odvojeno, **izlaz**: Sleep, Restart, Exit avalon i Shut down, od istog stakla kao i ostalo, bez boja (Vuk, 2026-12-25). Rade isto što i u glavnom meniju.

  **Bilo gde** (Vuk: "napravi da levi meni radi bilo gde u avalonu"): preko svakog ekrana, preko pretrage sa tastaturom i preko otvorenih opcija
  (ono ispod ostaje kakvo je i čeka), preko stranice u browseru, YouTube on TV i filma. Nad stranicom i filmom su oni prvi na
  kartici plejera, pa X pauzira njih. Mesto izabrano odatle napusti stranicu ili film (muzički sajt svira dalje) i avalon se otvori pravo na njemu; isto i pretraga i izlazak.
  Jedino dok avalon broji sekunde do vraćanja starog ekrana (Settings > Display) ne može. Kod: `ViewMenu.svelte`, `errand.ts`.

  Kursor ide kroz kockice u sve četiri strane i drži svoju kolonu. Meni ide ukrug: gore sa vrha je Exit avalon, pa je izlazak
  jednom gore i A (ranije dva puta gore, Vuk, 2026-12-21), a dole sa dna je opet vrh. Čim meni krene da odlazi, ono što se pritisne ide ekranu ispod.
- **Žive ikonice** (Vuk, 2026-12-10): kad se kocka (ili Home, +) izabere, njena ikonica jednom, tiho pokaže
  čemu služi, i vrati se kad kursor ode.
  Settings: kvadratići na klizačima odu na nova mesta. Library: gornja dva
  kvadrata zamene mesta (levi podignut preko desnog), pa donja dva; ode li kursor usput, svaki par mirno dođe do bližeg
  kraja (oba izgledaju isto), nikad ne skoči (Vuk, 2026-12-24). Home: kućica se iscrta
  jednom linijom. + (iz početka, Vuk, 2026-12-21: okvir sa plusom u sredini je ličio na kineski znak): na pločici
  u boji teme je samo plus. Kad se izabere, krakovi plusa se
  pruže i on se okrene četvrt kruga.
  Store (iz početka, Vuk, 2026-12-17: kesa mu se ne sviđa): radnja sa tendom i spuštenom roletnom. Roletna se
  namota pod tendu i radnja je otvorena, a u njoj stoji igra (2:3, kao omot); kad kursor ode, roletna se spusti.
  Browser: globus se okrene pola kruga, kao gurnut rukom, i polako stane izgledajući isto kao pre (1,9 s). Media (Vuk, 2026-12-25:
  „hocu redesign ikonice za media karticu"; pre nje su bili klapa, koja je samo za filmove, pa krug sa znakom play): dve spojene note, a greda koja
  ih spaja je malo otvorena filmska klapa, pa jedan znak kaže i muziku i film. Kad se izabere, klapa se podigne i spusti: zatvorena
  je baš greda tih nota; onda se opet otvori kao pre (1,7 s). `ClapNote.svelte`.
  Pomeraju se samo linije same ikonice, uvek iste debljine, ništa ne ulazi u nju i ništa ne poskakuje.
  Naslovi ekrana se ne animiraju. Library kasnije može da zavisi od broja igara i sati.
- **Settings** (iz početka, Vuk, 2026-12-29: „What it shows treba da bude u Screensaver, a ne ispod, ispod deluje kao totalno druga stvar”). Pravila,
  i za sve što se ubuduće doda:
  - **Ono što važi samo zbog drugog podešavanja stoji u njemu, nikad ispod njega.** Red sa strelicom na dole se **otvara na svom mestu** (Vuk, 2026-12-29: „da
    se stvarno expanduje i dok se expanduje da pomeri ovo dole”): njegova ploča raste na dole i gura ono ispod sebe, a ono u njoj stoji mirno i otkriva se.
    Otvoren je jedan red; kad se otvori drugi, prvi se zatvori istim pokretom. Strelica udesno znači da se ide na drugi ekran.
  - **Naslov se razlikuje od podešavanja na prvi pogled** (Vuk, 2026-12-29: „tekstovi su previše isti, ne zna se šta je naslov, šta je podešavanje”): naslov je
    najveći i podebljan (2.5vh, 700), podešavanja u njemu manja i tiša (2.2vh, 600), vrednosti i ono što se bira najtiši (2.1vh, 500).
    Sve stoji na **istoj ploči**, otvoreno nije tamnije (Vuk, 2026-12-29: „ovo što se otvori je tamnije pa bežimo malo od dizajna”).
  - **Kratka imena se biraju u samom redu** (Vuk, 2026-12-29: „previše ima informacija, nije jednostavno”; pre toga: „imena jezika su kratka i onda ne zauzimaju pola
    ekrana”): Language, Graphics, Start after, What it shows... **A** na mestu vrednosti pokaže sve što može, ništa se ne otvara i ne pomera; levo/desno bira, **A** potvrdi,
    **B** ili gore/dole ostavi kako je bilo. Taj red nema strelicu: strelica na dole je samo na redu koji se stvarno otvara. Šta staje u red računa se samo; duža imena
    (zvučnici) idu jedno ispod drugog.
  - **Redovi su široki najviše 100vh** (Vuk, 2026-12-29: „previše prostora ima između”), da ime i vrednost ne budu daleko.
  - **Jedan red, jedna linija:** ime levo, desno vrednost, prekidač (**A**), traka (levo/desno) ili strelica. Dok je red otvoren, vrednost se skloni. Objašnjenje stoji samo u dnu ekrana, samo za
    izabrani red, i samo kad ime ne kaže dovoljno. Ikonice imaju samo redovi kategorije; u otvorenom redu su samo reči, u liniji sa imenom iznad.
  - Redovi su u grupama, malo razmaknuti, bez naslova grupa. Kategorija treba da stane na ekran bez skrolovanja (do 9 redova).
  - Jačine nemaju procenat, samo tanku traku, levo/desno po 20. deo (0 je Off, početno 18 od 20, za koliko su zvuci napravljeni).
  - Levo ili **B** zatvara ono što je otvoreno i ostaje na tom redu, a sledeće izlazi na kategorije. Settings pamti gde je ostao (povratak iz Hidden games je na istom redu).
  - Šta sve ima piše u `lib/settings/pages.svelte.ts`: novo podešavanje je tamo jedan red. Izgled reda je `SettingRow.svelte`, kretanje `views/Settings.svelte`.
    Čuva se na računaru. Settings ide i u Steam verziju.
- **Ekran (TV mod)** (Vuk, 2026-12-17): Settings > Display > **Screen**. Početno je "Main screen": avalon je na glavnom
  ekranu, a ostali se ne diraju. Kad se izabere drugi (TV, po imenu koje mu je dao proizvođač), dok avalon radi upaljen je **samo
  taj ekran**, pa se i igre otvaraju na njemu. Razlog: kad TV ponavlja monitor (Duplicate), slika može da se cepa, jer se dva ekrana
  ne osvežavaju u istom trenutku ni kad su oba na 60 Hz.
  - **A** na redu otvara spisak povezanih ekrana. Posle izbora pita "Keep this screen?"; bez odgovora se za 15 s vraća sam,
    za slučaj da se na novom ekranu ništa ne vidi. Red se vidi samo kad ima više od jednog ekrana ili je neki već izabran.
  - Ekran koji je sam u rasporedu zadržava rezoluciju i Hz koje mu je korisnik dao. Ako je bio duplikat ili ugašen, dobija one
    za koje je napravljen.
  - Po izlasku se ekrani vraćaju na raspored koji Windows pamti kao korisnikov; avalonov raspored se nikad ne čuva u
    Windowsu. Ako se avalon sruši, vraća ih sledeće paljenje avalona ili restart računara.
  - Ako izabrani ekran nije povezan, avalon je na glavnom. Kad se taj ekran pojavi (TV upaljen kasnije), avalon pređe na njega.
    Promenu koju korisnik sam napravi (Windows+P) avalon ne ispravlja, samo popuni ekran na kom je.
  - Radi samo na Windowsu; na ostalim sistemima reda nema.
- **Graphics** (Vuk, 2026-12-21): Settings > Display > **Graphics**, High ili Low. High crta 60 puta u sekundi, Low 30.
  **Rezolucija je uvek rezolucija ekrana**, na oba: slab računar dobija manje sličica, nikad mutniju sliku. Sve ostalo je isto.
  Pri prvom paljenju avalon sam izabere: dok stoji ime, grafička nacrta nekoliko slika veličine ekrana, pa ako joj treba
  predugo (ili procesor ima manje od 3 niti), bira Low (`lib/strength.ts`). Posle se menja samo rukom, i važi odmah.
- **Preuzimanja i prostor** (Vuk, 2026-12-23): jedan ekran, **Downloads** u View meniju. Levo su diskovi na kojima su igre: koliko je
  slobodno i traka (igre belo, ostalo sivo). Desno je lista: prvo šta se skida (koliko je stiglo od koliko, brzina, koliko još
  traje, traka; pa "Downloaded, installing" dok Steam raspakuje, i "Waiting in Steam" dok čeka red), a ispod sve instalirane igre od
  najveće. A otvara stranicu igre, Options: Uninstall, Verify files, Properties, a kod skidanja Steamov ekran za pauzu i red
  (to radi samo Steam). Sve se čita sa diska; brzina je prosek poslednjih 30 s, jer Steam upisuje na nekoliko sekundi.
- **Mirni ekran** (Vuk, 2026-12-23): Settings > Display > **Screensaver** > Start after: posle 2, 5, 10 ili 20 minuta bez ijednog dodira (početno 5, može
  i Off) sve nestane i ostane ono što je izabrano u **What it shows** (Vuk, 2026-12-28); izbor se odmah i pokaže. Početno je **samo svemir** (Vuk, 2026-12-27: bez sata i bez slika iz igara; „jedan prolaz, pa tranzicija, prolaz sa druge strane").
  Ništa na njemu nikad ne stoji, pa čuva OLED.
  - To je film tvog svemira (`scenes/space/film.ts`): kamera nisko i polako prolazi pored planeta 75 s, u jednom potezu, bez stajanja. Ima dubinu:
    što je blizu veliko je i prolazi brže, što je daleko jedva se pomera. Poslednjih 7 s se pretapa u sledeći prolaz, sa druge strane sistema i u
    suprotnom smeru, i tako u krug. Visina, udaljenost i mesto prolaza su svaki put malo drugačiji.
  - Tema je u filmu upola tamnija, zvezde su sjajnije i bliže prolaze brže, a lutalice su i iznad i ispod ravni orbita.
  - **Ime avalon** (Vuk, 2026-12-28): po ugledu na stare DVD plejere, ali sa našim imenom, jer je DVD logo zaštićen. Ime polako i pravo ide od ivice do
    ivice po mraku i oko sebe baca malo svetla. Gde dodirne ivicu, ona na trenutak zasija, a ime dobije boju druge avalonove teme. Na svakih minut do tri
    **stvarno** pogodi ćošak (putanja je tako izračunata, ne namešta se): odatle preko celog ekrana krene prsten svetla, a za njim se upale zvezde pa se ugase.
    Kod: `ui/src/savers`; ono što se odbija je samo `bounce/Mark.svelte` i tu može da stoji bilo šta.
  - **Addon može da donese svoj** (Vuk, 2026-12-28): `savers` u `addon.json` (ADDONS.md) je ime i strana preko celog ekrana. U What it shows stoji ispod
    avalonovih samo dok je addon upaljen; kad se ugasi, prikazuje se svemir, a izbor se vrati sa addonom. Tuđi zaštićeni znaci nikad ne ulaze u avalon.
  - Svemir počinje pretapanjem preko svemira sa Home (5 s). **Dodir samo budi**: prvi pritisak ne radi ništa drugo, film se za 0,65 s pretopi nazad, a sve je
    gde je bilo (i meni, i istraživanje svemira).
  - **Vizualizer** (Vuk, 2026-12-28: „da može da se bira stil a ne da se smenjuje sam, a možda i opcija da se smenjuje”, „samo iz media playera, tj. ne muzika za igre”):
    dok sviraju tvoje pesme iz Medije, umesto izabranog dolazi slika same muzike. Bira se u istom Screensaver, **With your music**: **Silk** (početno), **Mountains**,
    **Take turns** (druga slika sa svakom pesmom) ili **Off**. **Muzika igara ga nikad ne pokreće**, ni sajt. Boje su iz teme, preko njenog neba, bez planeta.
    - **I među screensaverima** (Vuk, 2026-12-29: „treba opcija u screensaverima da bude i audio vizualizer”): u What it shows je i **Music visualizer**, pa
      dolazi uvek, i kad ništa ne svira. Tada se sam mirno njiše, kao da čuje nekoliko tihih tonova (niko ih ne čuje), pa ne stoji nikad. Kad pesma
      krene, prati nju; na pauzi se smiri i posle 20 s opet sam krene. Stil je onaj iz With your music, a kad je tamo Off, Silk.
    - Kad počne nova pesma, slika, ime i izvođač stoje 6 s gore levo. Na pauzi se linije smire, a posle 30 s dođe ono iz What it shows.
    - Otvara se i odmah, i kad je Screensaver na Off: A na slici pesme koja svira, u levom meniju. Izbor u Settings se odmah vidi ako pesma svira.
    - Dugme kojim je pozvan (i on i svaki čuvar iz Settings) ne gasi ga dok se drži; gasi ga tek sledeći pritisak.
    - Zvuk se kopira iz plejera (`captureStream`), pa jačina ne menja sliku. Linux i macOS to nemaju: tamo se red ne vidi.
    - Rezolucija ekrana, 60 na High i 30 na Low. Na RX 6600 u 4K: Silk 21 % grafičke, Mountains 13 %, Home 12 %; u 1080p 6, 5 i 4 %, na Low oko 3 %.
      Kod: `ui/src/savers/music`.
  - Ne dolazi preko igre, filma i browsera, ni dok se uparuje džojstik ili pita za ekran. Muzika i ambijent sviraju dalje.
  - Crta se kao i svemir na Home (60 na High, 30 na Low); ono ispod se ne crta uopšte. U 4K na RX 6600 od 14 do 23 % grafičke (Home je u istoj probi 13 %).
- **Jačina ide ravnomerno** (Vuk, 2026-12-29: „na početku su koraci jaki, posle toga od pola do kraja” skoro ništa): svaki od 20 koraka je
  isto toliko decibela (2), pa se uhu svaki čini isti, od prvog do poslednjeg. Važi svuda: računar (i u overlayu i na telefonu), avalon, zvuci,
  ambijent, plejer, sajt i film. Ranije podešene jačine se prevedu tako da se čuje isto kao pre, samo traka stoji drugde
  (`loudness.ts`, `src-tauri/src/sound`). Windows svoj procenat računa drugačije, pa se njegov broj ne slaže sa našom trakom.
- **Zvuk računara** (Vuk, 2026-12-22): prva dva reda u Settings > Audio. **Computer volume** je jačina celog računara, i igara
  (levo/desno po 5%; pojačavanje skida i mute), a **Sound output** otvara spisak odakle zvuk izlazi: TV, zvučnici, slušalice.
  Ako Windows za pozive koristi drugi izlaz (recimo slušalice), taj ostaje kakav jeste.
  To su podešavanja sistema, pa ostaju i kad se avalon ugasi. avalon volume ispod njih je samo za ono što avalon pušta.
  - Pročita se kad se uđe u Settings i kad se avalon vrati napred, ništa se ne proverava u međuvremenu.
  - Linux (i SteamOS) preko `pactl`. Na Macu postoji samo jačina: za izbor izlaza nema komande, pa se taj red ne vidi.
- **Zapis o grešci** (Vuk, 2026-12-22): Settings > System > **Error report**. **A** sačuva na desktop jedan tekst fajl sa svim što je
  pošlo naopako u ovom i u prethodnom radu avalona, da može da se pošalje uz opis. avalon sam ništa nigde ne šalje.
  - Zapisuje se samo greška (iz interfejsa, komandi, web engine-a i samog avalona kad pukne) i kad su avalon i igra počeli i završili.
    Ako se avalon prošli put nije sam ugasio, i to piše. Zapis je mali (najviše 2000 redova) i ne raste sam od sebe.
  - U fajlu su i verzija, sistem, ekran, grafička, addoni i podešavanja. Umesto putanje korisnikovog foldera piše `~`.
- **Rezervna kopija** (Vuk, 2026-12-22): Settings > System > **Back up avalon** sačuva na desktop jedan fajl (zip) za novi računar,
  a **Restore a backup** ga vrati: izabere se fajl, avalon pita, pa se ugasi i ponovo upali sa svim iz njega.
  - U njemu su Home i shelfovi, sopstvene slike i manuali, dnevnik igranja, folderi i odgledano iz Media, podešavanja, sajtovi iz browsera.
    Nisu: izbor ekrana, preuzete slike (skinu se opet), prijave na sajtovima, addoni (oni su programi, instaliraju se ručno) i sačuvane igre.
  - Fajl se prvo ceo raspakuje i proveri sa strane, pa se tek na paljenju zameni. Ono što je bilo pre ostaje u avalonovom
    folderu pod `before-restore`. Ako nešto pukne usput, ostaje sve kako je bilo.
- **Ažuriranje iz avalona** (Vuk, 2026-12-22): avalon sam nađe novu verziju, a stavi je tek kad mu se kaže. Pogleda kad se upali i
  kad mu se vratiš posle pola dana. Bez interneta ćuti.
  - Kad je ima, prva stavka sistemskog menija je **Update to ...** i vodi na prvi red u Settings > System: "avalon 4.1.0 is here",
    dugme **Install**. Red pokazuje koliko je skinuto, avalon se pozdravi, instaler ga zameni i upali novog. Dok nove nema, isti red
    pogleda odmah (**Look now**). Dok je igra uključena ne stavlja se.
  - Skida se samo ono što je potpisano Vukovim ključem, i to baš za tu verziju; sve drugo avalon odbije. **Tajni deo ključa je samo
    kod Vuka i nikad ne ide u repo.** Javni deo i adresa stoje na jednom mestu (`plugins.updater` u `tauri.conf.json`). Dok tu nema
    javnog ključa, avalon ništa ne traži i red se ne vidi.
  - Spisak je `updates.json` u repou, a pravi ga `npm run build:release`. Ako repo postane privatan, menja se adresa tu i
    `AVALON_DOWNLOADS` pri pravljenju; verzija sa novom adresom mora da izađe **pre** nego što stara prestane da radi.
  - Steam verzija nema ništa od ovoga (Steam je ažurira). Na Linuxu važi samo za AppImage, pakete ažurira sistem.
- **Pretraga** (Vuk, 2026-12-22): jedno polje za igre, filmove, serije, albume, pesme, snimke, poznate sajtove i web. Prva je u View meniju
  (**Search**), a na tastaturi je otvara **F**, gde god da si. Piše se istom tastaturom za dva palca kao u browseru.
  - Ispod polja je najviše šest redova: šta je nađeno, sa sličicom i time šta je, i na kraju "Search the web for ...". Najviše tri iste
    vrste, dok ima i drugih. **Enter** odmah otvara prvi (malo je svetliji), a D-pad ide kroz ostale. Kad se napiše adresa, ona je prva.
  - Igra otvori svoju stranu preko Home, film, serija i album svoju stranu u Media, pesma i snimak odmah krenu.
  - Slova u redovima su krupna, da se čitaju sa kauča: ime 2,7vh, a šta je to 2,2vh (Vuk, 2026-12-23; bilo je 2 i 1,7).
  - Nalazi po početku, po rečima, po početnim slovima ("gta v") i po izvođaču, bez obzira na kvačice i znakove.
  - Traži se samo u onome što avalon već zna: ništa se ne čita sa diska ni sa interneta dok se kuca.
- **Kategorije u Settings** (Vuk, 2026-12-29; ranije deset), levo kolona sa ikonicom i imenom:
  - **Display** (ekran): Theme, Graphics, Screen; Screensaver (Start after, What it shows, With your music).
  - **Audio** (slušalice): Computer volume, Sound output; avalon volume, Interface sounds, Ambient music, Music player; Game Music.
  - **Home and Library** (kućica): Feed, Player on Home (Your music and sites, Game Music), Trophies on Home; Compact shelves, Themes in the Library, Add card; Hidden games, SteamGridDB key.
  - **Media** (ekran sa play): folderi četiri dela; Hidden, Details from the internet; YouTube on TV.
  - **Controls** (D-pad): Controllers, Pair a controller, Phone as a remote; Vibration, Touchpad always on, Controller light, Battery percentage, Invert rotation; Full PlayStation controller over Bluetooth.
  - **System** (čip): Version (verzija avalona; A traži novu); Language, 24-hour clock; Back up avalon, Restore a backup, Error report.
  - **Addons** (slagalica): addon manager.

  Izabrana kategorija stoji na ploči, ostale su prigušene; desno su njena podešavanja (prigušena dok je kursor levo). Gore/dole bira kategoriju, desno ili **A**
  ulazi, **B** iz kolone vodi na Home. Podešavanja nove kategorije se blago podignu na mesto, a red koji se otvara pravi mesto za 450 ms (`--motion-glide`, `--ease-scene`), sve odjednom i samo sa transform.
  **Theme**: sedam kvadratića u boji teme, levo/desno bira i odmah menja temu.
- Red je uvek iste veličine, gde god da je kursor, i stoji nisko: oko trećine ekrana (Vuk, 2026-12-17). Na pločici
  Home stoji tek malo više, koliko treba da ispod njega vire vrhovi kartica feeda. Gore sa Home red se spusti duboko
  i samo viri.
- Dok je otvoren meni (sistemski ili meni igre) ili ekran paljenja/gašenja, scena u pozadini
  miruje, da meni ne kasni. Scena se budi tek kad meni potpuno nestane. Meni se pali i gasi
  istom kratkom animacijom, brzom od prvog kadra: pozadina se zatamni ili razvedri za
  280 ms, a natpis i opcije se pojave ili nestanu još brže (160 ms), pa ništa ne ostaje
  da visi dok se meni gasi.
- **Opcije igre:** dugme sa tri crte na kontroleru (Menu na Xboxu, Options na
  PlayStationu) ili Tab na tastaturi otvara meni igre bilo gde gde je igra (početni red,
  Library). Meni izgleda kao sistemski, sa imenom igre iznad. Prva opcija je
  **Merge stats**: biraš drugu igru (npr. stari Mafia II pa Definitive Edition), i
  glavnoj igri se saberu sati, a achievementi se uzmu od one koja je dalje stigla. Ime,
  slike i sve ostalo ostaju glavnoj igri. Ako je nešto spojeno, tu je i **Unmerge stats**.
  Spajanja se čuvaju u `library.json`.
- **Version to play** (Vuk, 2026-12-15): na igri u koju je nešto spojeno, opcije (na redu, u Library i na strani igre)
  imaju tu opciju: spisak spojenih igara sa štiklom na onoj koju **Play** pokreće. Početno je to ona sama.
  Tako se vidi original (Mafia II), a Play otvori Definitive Edition. Sve što se vidi ostaje od originala; Play / Install,
  skidanje, Verify i Uninstall važe za izabranu verziju, a ispod dugmeta piše "Plays Mafia II: Definitive Edition".
  Važi i kad je druga verzija sakrivena. Unmerge vraća na staro. Vuk ga nije našao (2026-12-23), pa se zove **Version to play
  and install**, prva je opcija na strani igre, i avalon to sam pita čim se dve igre spoje.
- Kućica: krov bez vrata, krov viri sa strane preko zidova; iste tanke linije kao ostale ikonice.
  Pri otvaranju kursor stoji na pločici Home.
- **Library** je sinhronizovana sa Steam kolekcijama (shelfovi): čitaju se sa diska
  (`userdata/<nalog>/config/cloudstorage`), samo statične kolekcije (bez Steamovog "Hidden" i
  dinamičkih). Svaki shelf ima naslov i omote jedan do drugog; posle svih shelfova idu **Other
  games** (sve igre koje nisu ni na jednom prikazanom shelfu), A do Z u jednom nizu, bez slova.
  Igra u više shelfova se vidi u svakom. Unutar shelfa igre su A do Z dok ih ne pomeriš.
  **A** otvara stranu igre, **B** nazad.
- **Move u shelfu:** opcije igre na shelfu > **Move**: strelice nose igru unutar shelfa, **A**
  spusti (čuva se u avalonu, Steam se ne menja), **B** otkaže.
- **Uređivanje shelfova** je u Library, preko opcija igre > **Edit shelves** (naslovi shelfova se
  ne biraju, pa skrolovanje ide samo kroz igre). Otvara **Shelves**: redovi kao u Settings sa imenom, brojem igara i pill
  prekidačem (prikaži ili sakrij shelf). Dugme opcija otvara meni shelfa: **Move** (podigne shelf,
  gore/dole ga nosi, **A** spusti; isto i držanje RT) i **Pin to home** / **Unpin from home**.
  Nov shelf sa Steama ide na kraj.
- **Pin this shelf** (Vuk, 2026-12-14): u Library, opcije bilo koje igre na shelfu imaju **Pin this
  shelf** / **Unpin this shelf**: shelf se odmah pinuje na Home. Pinovan shelf ima pored imena
  istu kućicu koju nose i igre na početnom redu, samo bez senke (Vuk, 2026-12-29).
- **Shelfovi na Home** (Vuk, 2026-12-14): pinovani shelfovi su "trake" igara desno od pločice
  Home, istim redom kao u Shelves (prazni se ne prikazuju). Red je zaključan: kocke
  i Home se nikad ne pomeraju gore-dole. Sa igre (ili +) **D-pad dole**: igre koje su bile
  tu odu gore i nestanu, a igre sledećeg shelfa klize gore na njihovo mesto; **gore** vraća
  prethodni. Dok je kursor na Home ili kockama levo od njega, shelfovi ispod se ne vide (tu će
  kasnije biti vesti); dolaze tek kad se uđe u igre i ide dole (Vuk, 2026-12-15). Kursor ostaje u istoj koloni (na kraćem shelfu na poslednju
  igru, a sa njega dalje opet u svoju kolonu, dok se ne ode levo ili desno; isto u Library, 2026-12-21). Kad se gore-dole drži,
  shelfovi prolaze u redu kao lista: svaki je ceo dok prolazi kroz red, kutije su okrenute hrptom, a izabrana se okrene tek na
  shelfu na kom se stane; tako prolaze i police u Library (Vuk, 2026-12-21: "kada se ide gore dole kroz kolekcije brzo baguje"). **Levo** sa prve igre bilo kog shelfa je odmah pločica Home, a desno sa nje opet taj shelf.
  Imena shelfova (PlayStation 2...) se ne pišu: to je posao teme (vidi Shelf themes). **B** sa bilo
  koje igre, na redu ili na bilo kom shelfu i koliko god daleko se otišlo, vraća pravo na pločicu Home (Vuk, 2026-12-24; ranije je sa shelfa vraćao na
  igre glavnog reda). **A** otvara stranu igre, opcije
  su kao u Library. Ide samo klizanje i providnost. Home pamti na kom je shelfu bio kad se ode u drugi ekran.
- **Redosled igara na pinovanom shelfu** (Vuk, 2026-12-15) menja se odmah na Home, isto kao na glavnom redu:
  opcije igre > **Move** (prva opcija), Move na strani igre ili držanje RT. To je isti shelf kao u Library, pa
  novi redosled važi na oba mesta.
- **Add kartica** (Vuk, 2026-12-15): na kraju svakog pinovanog shelfa na Home stoji **+**, obučen u temu shelfa (prazna
  kutija sa plusom umesto omota). Naslov je "Add to PlayStation 2". **A** otvara sve igre od A do Z: A stavi igru na
  taj shelf ili je skine, igre koje su na njemu imaju štiklu u uglu, **B** vraća na istu karticu. Shelf se menja samo u
  avalonu (i na Home i u Library), Steam kolekcija ostaje kakva jeste. Gasi se u Settings > Home and Library > **Add card**.
- **Shelf themes** (Vuk, 2026-12-15): pinovan shelf može da ima temu. Bira se u opcijama shelfa (Shelves)
  ili u opcijama bilo koje igre na pinovanom shelfu: **Shelf theme**, pa spisak sa štiklom na
  izabranoj. Čuva se u `library.json`. "Shelf themes" je ime za sada, dok se opseg ne poveća.
  - **Covers** (obični omoti) je početno. avalon ima jednu svoju temu, **Cases**: obična tamna 3D kutija sa
    imenom igre na hrptu. Ostale teme donose addoni (`shelfThemes` u `addon.json`, vidi ADDONS.md); tema
    je samo opis i slike, crta je avalon. Kad se addon ugasi, shelf se vrati na Covers, a svoju temu
    dobije nazad kad se addon upali.
  - **Kutije** su prave 3D kutije, visine i širine kao prave. Izabrana se okrene ka tebi (18 stepeni) i, kad kutije stoje
    nakrivljene, cela se uveća (1,12x); među hrptovima se samo okrene. Svetlo ni okvir nema nigde dok igra jedan, ni u Library, i odsjaj ne
    klizi (Vuk, 2026-12-16).
  - **Compact shelves** (Vuk, 2026-12-15; Settings > Home and Library, početno upaljeno): kutije stoje jedna do druge kao na pravoj
    polici, vide se samo hrptovi, a izabrana se okrene i vidi se cela; one posle nje se sklone u stranu. Kursor ide duž
    police, a polica klizi tek kad ne staje na ekran. Važi i na Home i u Library, samo za shelfove sa temom koja ima kutije.
    Ugašeno: kutije stoje nakrivljene (34 stepena, vidi se i hrbat i prednja strana).
    Predugačko ime na hrptu se napiše sitnije, kao na pravom, a tema sama bira slova i veličinu (Vuk, 2026-12-15).
  - **Pozadina teme zna za shelf:** dobije za svaku igru sa tog shelfa broj sati i da li je perfect, i na kojoj je kursor
    (ne i koja je igra), pa može da ih prikaže. Zna **samo za svoj shelf** (Vuk, 2026-12-16): dok se prelazi na drugi i
    ona bledi, ostaje joj ono što je imala, nikad igre shelfa na koji se prešlo.
  - **Pozadina teme** zameni sliku igre dok je kursor na igrama tog shelfa, a ime teme stoji desno iznad reda.
    Na strani igre je slika igre, kao i uvek. Meni, slova i sve ostalo ostaju avalonovi.
  - **Igra se pali u pozadini svoje kutije** (Vuk, 2026-12-29), a ne u svemiru: polica nestane, scena teme ostane i dobije `starting`
    (ADDONS.md), pa sama pokaže da igra kreće. "starting game" je isti, na istom mestu; nema logoa, kutije ni diska. Važi kutija same igre;
    bez nje kutija shelfa sa kog je otvorena; a otvorena sa glavnog reda ili iz feeda, prvi njen shelf koji ima temu.
    Bez kutije, ili u kutiji bez pozadine (Cases), kreće u svemiru kao i do sada. Scena kojoj treba da se učita dođe preko svemira.
  - Strana igre otvorena sa tog shelfa ima istu kutiju umesto omota.
  - **Kutija za svaku igru posebno** (Vuk, 2026-12-28): u Library, u opcijama igre, **Game box**, pa spisak svih kutija. Može i
    na igri pinovanog shelfa na Home. Kutija igre je jača od teme shelfa i ide sa njom na svaki shelf; "Same as the shelf" je
    vraća na ono što nosi shelf. Čuva se u `library.json`. Tako na istom shelfu stoje igre raznih konzola. Glavni red na Home
    ostaje sa običnim omotima.
    - Kad svaka igra na shelfu ima kutiju, stoje kao hrptovi (Compact shelves). Ako je makar jedna običan omot, sve se
      vide spreda. Sve stoje na istoj polici, svaka svoje visine.
    - Pozadinu i ime i dalje daje samo tema celog shelfa. Bez nje je slika igre. **Vuk još nije odlučio** šta treba da bude iza
      mešanog shelfa: avalonova pozadina ili slika igre.
  - **Kutija se ne otvara** kad se igra pali i nema diska (Vuk, 2026-12-28: ta animacija je uklonjena, ni za jednu temu je ne vraćati).
    Igra iz kutije se pali isto kao i svaka druga.
  - **Izabrani omot ne dodiruje naslov iznad** (Vuk, 2026-12-29: „ovde okvir dodiruje naslov iznad”): kad poraste, do slova u naslovu ostane oko 1,5vh, i kod omota i kod kutija.
  - **I u Library** (Vuk, 2026-12-15), po izboru: Settings > Home and Library > **Themes in the Library** (početno upaljeno, od kad postoji compact). Shelf sa
    temom i u Library stoji u svojim kutijama, sa kućicom ili štiklom u uglu kutije; pozadine teme tu nema, jer je
    na ekranu više shelfova odjednom. Dok je upaljeno, temu može da dobije i shelf koji nije pinovan.
  - Pozadine tema pinovanih shelfova se naprave jednom, jedna po jedna dok se avalon pali, i ostaju spremne (miruju dok
    se ne vide), da prelazak na shelf ne zasekne.
  - Na ekranu se crtaju samo kutije koje se vide. Prva kutija svake teme se pripremi dok se avalon pali, da prvi ulazak na shelf ne zasekne.
- **Dugačak meni** (više od 8 opcija) pokaže ih 8, a spisak klizi za kursorom; bleda opcija na kraju znači da ih ima još.
- Kad igra nestane ispod kursora (Remove from home na redu, Hide u Library), kursor ide na
  sledeću igru, a ako je bila poslednja, na prethodnu (ne na prvu).
- **Hide game:** u opcijama igre u Library. Sakrivena igra nestaje svuda (Library,
  red, scena) dok se ne vrati u **Settings > Home and Library > Hidden games** (**A** = Show again).
  Na redu igra čuva mesto i vrati se na njega.
- **Opcije igre na početnom redu:** **Move** i **Remove from home** (igra ostaje u Library).
  Ikonice (Vuk, 2026-12-21): Move je omot sa strelicom levo i desno (kod shelfa traka sa strelicama gore i dole), a Remove
  from home kućica sa Home pločice sa minusom u sebi; Add to home je ista kućica sa plusom.
  **Move**: igra se podigne, red se podigne na sredinu ekrana a pozadina zatamni (da se vidi
  da se igre slažu), levo/desno nosi igru (ona je iznad ostalih, one prolaze ispod), **A**
  spusti (čuva se), **B** vrati igru na staro mesto.
- **Držanje RT = Move** svuda gde Move postoji (red i pinovani shelfovi na Home, igre na shelfu u Library,
  shelfovi u Shelves): povučen RT podigne ono što je izabrano, dok se drži D-pad ili stik
  ga nosi, pušten RT ga spusti i sačuva, **B** ga vrati na staro mesto. RT hvata kad se
  povuče preko pola, a pušta tek kad se skoro sasvim otpusti (prst koji miruje ne ispusti
  igru). Na tastaturi isto radi držanje **Shift**. RT na pločici koja se ne pomera samo
  kucne; dok se istražuje svemir RT i dalje zumira. Hvatanje i puštanje imaju svoju meku,
  malo dužu vibraciju.
- **Red dok se nosi igra:** izabrana pločica inače stoji na levoj ivici. Dok se igra nosi
  (Move ili RT), sa svake njene strane se vide bar dve pločice: kad se podigne, red klizne
  udesno da se vide dve levo od nje, a red ga prati tek kad igra stigne do te dve s kraja
  (nije zaključana na sredini). Kad se spusti, red se vrati na levu ivicu.
- **Pozadina iza ekrana** (Vuk, 2026-12-21; ranije je iza svega bila samo boja): iza ekrana sa igrama i slikama (Library, Add games,
  Wishlist, Merge, Hidden games, Media, Browser) vidi se **zamućen svemir**: kad se uđe, svemir priđe bliže i nežno
  izađe iz fokusa (700 ms), **pa se tu i dalje polako vrti** (Vuk, 2026-12-21; ranije je mirovao); kad se izađe, izoštri se. Tako
  je i kad se ulazi i izlazi brzo, i kad se usred toga otvori meni. Iza ekrana gde se nešto podešava (Settings, Shelves, folderi i
  sakriveno iz Media) planete nestanu i ostane **samo boja teme**. Preko oba ide blago zatamnjenje. Zamućenje radi sam svemir,
  na maloj slici, a kad se sve smiri cela pozadina postane **jedna mala slika** (`lib/sheet.ts`) koja se crta 30 puta u sekundi.
  Ispod menija, iza slike filma i kad avalon nije ispred, stoji.
- **Gore desno na Home:** sat, tanka crta, Steam ime i kvadratna profilna slika (čita se sa diska,
  nalog sa kojim se Steam poslednji prijavio). Desno od slike su sati i broj pehara, samo da se vide: kursor tamo ne ide (Vuk, 2026-12-23). Status
  online je izbačen (avalon ne može pouzdano da ga zna). U Settings **24-hour clock**
  (uključen); isključen je 12h sa AM/PM.
- U Settings **Invert rotation** (isključen): dok se istražuje svemir, desni stik okreće i
  naginje scenu na obrnutu stranu (oba smera, levo-desno i gore-dole).
- Sati i achievementi su poznati za svaku igru koju poseduješ, ne samo za igre u redu.
  Čitaju se sa diska (Steam `localconfig.vdf` i `userdata/<nalog>/config/librarycache`),
  bez prijave i bez interneta.
- Uputstva za dugmad koriste prave dugmiće kontrolera koji se poslednji koristio:
  Xbox Series (A, B), DualSense (krstić, kružić) ili tastatura (Enter, Esc, strelice).
  Minimalistički: ceo beo krug sa izrezanim simbolom, tastatura bela pločica: **svaki taster
  svoja pločica** (strelice, Q E R F, + −), ne jedan spojen pravougaonik. Sve pločice su iste visine;
  strelice, Enter, Tab, PgUp/PgDn, Space i + − su nacrtani tamnom tankom linijom na pločici (nisu
  znakovi iz fonta), a Esc i slova ostaju napisani (Vuk, 2026-12-14). D-pad je bez
  strelica: krakovi koji se koriste (levo i desno) svetle, ostatak i sredina su tamni.
  Okidači (LT/RT, L2/R2) su viđeni spreda, spoljni gornji ugao im je zaobljen kao na
  pravom kontroleru, a ostali uglovi malo zaobljeni; isto bumperi (LB/RB, L1/R1) (Vuk, 2026-12-10).
  Kružić je najveći od četiri znaka na DualSense-u, kao na samom džojstiku, da se ne zameni sa tačkom; kvadrat i
  trougao su malo porasli uz njega, a krstić je isti (Vuk, 2026-12-23).
  Slova A i B su iz Montserrata, krupna u krugu. Dok se ništa ne pritisne, prikazuje se Xbox.
- Povratak iz drugog ekrana vraća izbor na kocku ili pločicu sa koje se otišlo. Ko sa jednog ekrana levim menijem ode na drugi, vraća se
  na pločicu Home (Vuk, 2026-12-24: iz Settings ga je „teleportovalo" na kocku Settings, na kojoj je kursor stajao od nekog ranijeg ulaska).
- **Sistemski meni:** glavno dugme kontrolera (Xbox, PS...) ili Home na tastaturi otvara
  i zatvara meni preko svega: "Sleep", "Restart computer", "Exit avalon" i "Shut down computer"; kursor je kad se otvori na
  Exit avalon. Gore/dole bira,
  **A** izvršava, **B** zatvara. Pozadina se zatamni (to ostaje), meni se nežno pojavi.
  Svaka opcija je pravougaonik od tamnog stakla sa tankom belom linijom, a ikonica i tekst su beli. Izabrana je
  malo veća i obasjana bojom teme (Vuk, 2026-12-21: skroz bela dugmad previše upadaju u oči, avalon je taman).
  Isto važi za opcije igre, meni addona, View meni i spiskove u Browseru. Beli su ostali samo Play na strani igre, kao
  glavno dugme, i prekidači kad su upaljeni. Kvadratići u meniju addona su isto tamno staklo: upaljen svetli, ugašen je
  prigušen. Crvena je i dalje samo za Uninstall.
  Ikonice: mesec (Sleep), kružna strelica (Restart), vrata sa strelicom (Exit avalon) i znak za gašenje (Shut down computer).
  **Sva četiri izlaza prvo pitaju „Are you sure?”** (Vuk, 2026-12-28), ovde i u levom meniju, i preko sajta i filma: ispod pitanja je to što je
  izabrano, po imenu, i Cancel. Kursor je na Cancel, pa dvaput pritisnuto A ne gasi ništa. B i Cancel vraćaju tamo odakle se došlo (`away.ts`).
  Kad se izabere, pitanje bledi celo odjednom: zatamnjenje, ponuđeno i znakovi dugmića ispod (Vuk, 2026-12-29).
  Update i vraćanje backup-a ne pitaju ovako: imaju svoje pitanje.
  **Sleep** nema oproštaj: meni se skloni, muzika se pauzira i računar zaspi, a kad se probudi avalon (i igra iza njega) je kako je i ostavljen.
  **Restart** ima isti oproštaj kao gašenje, sa natpisom "restarting". Na laptopovima koji nemaju pravi sleep (Modern Standby)
  avalon ugasi ekran, i oni onda sami odu na spavanje.
- **Na početku je odmah avalon** (Vuk, 2026-12-28): mandiclab više ne stoji pre njega, paljenje je kakvo je i bilo. Naše oznake ne smeju
  da remete avalon, samo da ga začine.
- **Znak mandiclab** (Vuk, 2026-12-28) je samo krunica, na jednom mestu u avalonu: Settings > System, kao ikonica reda **Version**, u istim linijama kao
  ostale ikonice. Na dnu levo mu se nije uklopila (2026-12-29), pa tamo više nema ničega. Predlozi sa belom krunicom na Home, u meniju, pri paljenju i pri
  pokretanju igre su odbijeni: napadno je i liči na reklamu. U instaleru (bočna slika prve i poslednje strane) i dalje piše mandiclab.
- **Paljenje:** crn ekran, polako se pojavi **avalon** uz tihi zvuk paljenja, dok se iza
  učitavaju igre i pozadine; onda se upale svetla teme i ekran se pretopi u početni.
  Traje najmanje 2,5 s (duže ako učitavanje traje duže).
- **Pozdrav pri paljenju:** uvod traje oko 4,3 s do početnog ekrana: crno se digne za
  1,2 s, "avalon" stoji najmanje 1,5 s (duže samo ako učitavanje traje). Kad krene da
  nestaje, svemir se pali do punog sjaja za 1,5 s, a za 0,35 s izroni **"welcome back,
  Ime"**, stoji oko 1,4 s i nestane pre nego što stigne početni ekran (poslednjih 0,6 s).
  Buđenje traje 2,8 s.
- **Naše rečenice** ("welcome back", "see you soon", "shutting down", "starting game") su
  uvek malim slovima, u jednom redu, ista slova (tanka, razmaknuta); ime ide posle zareza
  kakvo jeste. Iza teksta nema ni senke ni blura (Vuk nije hteo tamno iza teksta), samo
  tanka senka slova, koja se meko gubi na sve strane, bez odsečene ivice (Vuk, 2026-12-16).
- **Gašenje:** meni nestane, scena se polako zatamni, na sredini piše **"see you soon, Ime"**
  ili "shutting down" uz tihi zvuk gašenja. Traje najmanje 2 s. Isto i za X / Alt+F4.
- Igre na početnom ekranu su u redosledu koji korisnik namesti; nova igra ide na kraj.
- Spisak se čuva u `library.json` u podacima aplikacije.
- Prikazuju se samo igre: Steam alatke i programi (OBS, Krita, Blender...) se ne prikazuju.

## Feed

Novosti o tvojim igrama, ispod reda na Home (Vuk, 2026-12-17).

- Dok je kursor na pločici Home ili na kockama (Vuk, 2026-12-25), ispod reda vire vrhovi kartica. Na igrama feeda nema. Dole sa Home (i iz donjeg reda kocki)
  otvara feed, gore iz prvog reda ili B vraća na Home, A otvara karticu.
- **Dok vire, kartice su u boji teme** (Vuk, 2026-12-28: „previše šareno i ne uklapa se u avalon"): istih oblika i istog rasporeda, u boji
  kocki iznad njih, ali tamnije, da kocke ostanu prve. Kad se krene dole, dok se dižu, boja se jedna za drugom rastopi u njihove slike;
  nazad brže opet dobiju boju teme.
- Feed je grid bez rupa: prva kartica je velika, pored nje dve obične, a ispod redovi po tri, ili široka i obična. Skroluje se redovima
  (Vuk, 2026-12-17).
- **Slika se vidi** (Vuk, 2026-12-25: „male kartice su premale, a preko njih šta god da je, veliko je i prekriva ih"): obična kartica je za
  trećinu šira i viša nego ranije (tri u redu umesto četiri). Preko nje su samo mali natpisi gore i dole, zatamnjeno je samo iza njih, a
  planeta je manja. Umanjena slika sa belim okvirom preko iste te slike je izbačena; datum stoji u redu ispod broja.
- **Slova za TV** (Vuk, 2026-12-28: „pojedini tekstovi na feed karticama previše mali za TV"): ništa na kartici nije sitnije od 2,45vh (26
  piksela na 1080p, koliko traži Xbox; Apple za TV traži 23), na velikoj 2,9vh; bilo je 1,6. Brojevi su krupniji i malo deblji. Red kartica
  je viši (32vh umesto 28,4) i počinje više, jer gore više nema slike, pa veća slova ne pokrivaju sliku na kartici.
- **Iza kartica je zamućen svemir** (Vuk, 2026-12-28: „previše za oči da se menja cela pozadina jer su kartice sve druge boje"; ranije je
  pozadina pratila izabranu karticu), isti kao iza Library. Slika igre dođe preko ekrana tek kad se iz kartice otvori njena strana, a
  zamućena kad se čita (patch notes, nedelja). Svetlo na kontroleru prati karticu, a muzika igre ne: dok se
  lista feed ništa ne počinje da svira, tek kad se otvori strana igre (Vuk, 2026-12-29). Naslov iznad kartica je cela
  vest u jednoj rečenici.
- Najviše jedanaest kartica, i samo kad ima šta da se kaže. Ništa se ne izmišlja da bi feed bio pun: kad nema vesti, nema
  feeda, i red stoji kao i pre. Bez reklama i bez tuđih vesti. Preporučuje se samo ono što već imaš: serija iz tvojih
  foldera (Vuk, 2026-12-23).
- Karticu koja je viđena u tri dana više ne pokazuje.
- Spojene igre su u feedu jedna igra: pokazuje se samo glavna, a vesti spojenih su njene (Vuk, 2026-12-17).

**Kartice** (ovim redom)
- **Wishlist**: igra sa tvoje Steam wishliste je izašla ili je na popustu, do kad, i ako je to najniža cena koju je
  avalon video. A otvara njenu stranicu u Steam store-u. Uključeno od početka. Čita se bez ključa i bez prijave, pa
  wishlist mora da bude javan na Steamu.
- **Milestone**: okrugao broj sati ili svi achievementi, sa igrom kao kuglom iz svemira (iste boje i šare). A te vodi
  do nje u svemiru.
- **Na današnji dan**: tvoje slike i achievementi iz ranijih godina. A otvara slike tog dana.
- **Prošle godine u ovo vreme** (Vuk, 2026-12-21): tvoje Steam slike iz jedne igre, od pre godinu dana (do 15 dana oko
  današnjeg datuma), pa od pre dve i više; ako ih nema, od pre pola godine, pa od pre mesec dana. Od svega se uzima dan
  sa najviše slika. A ih otvara preko celog ekrana. Kad se kartica vidi u tri dana, dolazi sledeći takav dan. Čita se
  sa diska; gasi se zajedno sa Memories.
- **Skoro savršeno** (dve igre najviše): ostalo je još par achievementa. A otvara samo one koji fale, najlakši prvi.
- **Update**: igra koju igraš je dobila update. A otvara patch notes, LB/RB ide na sledeći.
- **Tvoja nedelja**: ponedeljkom, koliko si i šta igrao po danima; krajem decembra cela godina.
- **Serija** (Vuk, 2026-12-23), jedna, na drugom mestu: sledeća epizoda serije koja se gleda (ili ona koja je ostala na pola),
  sa crticom za svaku epizodu sezone; A je odmah pušta. Kad se nijedna ne gleda, jedna serija iz tvojih foldera koja još nije
  počela, svaki dan druga, a nedavno dodate prve; A otvara njenu stranicu. Ne prebacuje: o seriji ostavljenoj duže od
  45 dana se ne pita. Pravi se od onoga što avalon već zna, diskovi se zbog nje ne pregledaju. Settings > Home and Library > Feed > Series.

- **Cela wishlist**: poslednja kartica, vodi na njen ekran.

**Wishlist**
- Cela tvoja Steam wishlist u avalonu (Vuk, 2026-12-17). Ima svoje dugme: **X** na kocki Store, jer se sa nje i kupuje;
  nema svoju kocku (Vuk: ne preko feeda i ne preko glavnih kartica; mesto je izabrao Claude). I dalje se stiže i iz feeda
  i iz View menija sa bilo kog mesta. **B** vraća na Home, na kocku sa koje se otišlo.
- Na dnu svakog omota piše cena (sa procentom kad je na popustu), ili zašto je nema: Free, Unavailable (Steam je više
  ne prodaje), "EA Play" kad se dobija samo uz pretplatu, ili kad izlazi ("Q1 2027",
  "Coming soon") (Vuk, 2026-12-17). Cena je ona koju Steam pokazuje za samu igru, ne najjeftiniji dodatak uz nju.
- Opcije otvaraju **Sort by**: Biggest discount (od početka), Lowest price, Highest price, Newest, A to Z, Your order.
  Izbor se pamti. Kod cene i popusta igre koje tek izlaze i one koje se ne prodaju idu na kraj, u svoje grupe
  (Vuk, 2026-12-17).
- Igre koje već imaš se ne pokazuju. A otvara igru u Steam store-u; kupuje se uvek tamo.

**Iza**
- Prvi put feed se pravi dok se avalon još pali. Posle toga je uvek odmah tu.
- Dnevnik igranja: avalon od sad piše kad si šta i koliko igrao, samo na ovom računaru. Od njega se prave nedelja i
  godina, pa prve dolaze tek kad se skupi cela nedelja, odnosno godina.
- Feed se pokaže odmah sa diska, a pravi se iz početka kad se avalon upali, posle igre, posle ponoći i na šest sati.
  Dok si u feedu, kartice se ne menjaju.
- Settings > Home and Library > Feed: ceo feed i svaka vrsta kartice se gase posebno. Ugašen wishlist se i ne pita od Steama.

## Browser

Svoj browser, da se za YouTube i ostalo ne izlazi iz avalona. Ulaz: kocka Browser na Home ili View meni >
Browser. Kod: `src-tauri/src/browser`, `ui/src/lib/browser`, `views/Browser.svelte`.

**Pogon**
- WebView2 (isti na kom radi i avalon) sa pravim uBlock Origin Lite, skinutim sa njihovog GitHub-a i proverenim po
  otisku. Jednom dnevno se gleda ima li nove verzije; ona se stavi kad se browser sledeći put otvori.
- Prva stranica čeka da uBlock zaista proradi (oko 0,8 s, najviše 5 s; 2026-12-22). Ranije se otvarala čim je dodat, pre
  njegovih skripti, pa je YouTube otvoren sa početne strane imao reklame dok se ne izađe. Ako ne proradi, štit u traci je
  precrtan.
- Zašto ne Firefox: bio bi tuđ prozor preko avalona, bez naše trake, kursora i tastature. Pun uBlock Origin više ne radi
  ni u jednom browseru na Chromiumu, a Lite je od istog autora i čisti i reklame na YouTube-u.
- Dva prozora: dole stranice, preko njih providan prozor avalona sa trakom, kursorom, tastaturom i menijem. Stranica
  nije deo avalona i ne može da dohvati ništa njegovo.
- **Windowsov kursor se ne vidi** ni na trenutak (Vuk, 2026-12-29): skloni se pre nego što se prozor browsera ili filma pokaže, a vrati se
  tek kad se taj prozor zatvori (`layers.rs`).
- **Dva prsta levo i desno na touchpadu** (Vuk, 2026-12-29) idu kroz stranice kao na laptopu: prsti udesno nazad, ulevo napred, jednom po
  potezu, i nikad van browsera. Ako pod prstima nešto samo ide levo i desno (red filmova), pomera se ono, a stranica se menja tek novim
  potezom kad je to već na kraju. Preko celog ekrana (film) ne radi ništa (`swipe.ts`, `page.js`).
- Dok je stranica otvorena avalon iza nje miruje, kao iza igre. Kad se izađe, stranice se gase cele, osim one koja pušta zvuk i onih koje su sačuvane (dole).
- Profil (prijave, kolačići) je svoj, u podacima avalona (`browser/profile`). Lozinke se ne pamte.

**Svira i kad se izađe** (Vuk, 2026-12-24: „da YouTube i YouTube Music i šta god već radi i u pozadini kada se izađe iz browsera")
- **Šta svira dalje** (Vuk, 2026-12-24: TikTok je svirao i posle izlaska; „one koje puštaju samo muziku one da, a ove druge da se drži B"):
  **muzički sajtovi** (YouTube Music, Spotify, pa Apple Music, SoundCloud, Deezer, Tidal, Bandcamp...; spisak `MUSIC_HOSTS` u `apps.ts`) sviraju dalje
  kako god da se izađe. **Svi ostali** (YouTube, TikTok, Twitch, Netflix...) se ugase, osim ako se izađe **držanjem B** pola sekunde; to radi odakle
  god, a u meniju na stranici je isto što i „Leave it playing".
- **Držan B čuva stranu kakva je, svirala ona ili ne** (Vuk, 2026-12-28: „da kada se u browseru drži B tab ostane upaljen", „tipa pauziran klip za
  kasnije"): pauziran klip ostaje na istoj sekundi, a strana na istom mestu. U meniju je to **Keep it open**. Kratak B gasi samo stranu na kojoj si;
  ranije sačuvane ostaju.
- **Sačuvana strana spava**: dok je niko ne gleda i ne svira ne radi ništa, a Windows sme da joj uzme memoriju. Probudi se kad se na nju vrati ili kad se pusti iz
  avalona. Ona koja je svirala pa stala zaspi posle 30 s, da između dva klipa ne propusti sledeći.
- Čuva se najviše **pet** strana koje ne sviraju; za šestu ode najstarija.
- **Tabovi ostaju i kad se avalon ugasi** (Vuk, 2026-12-29: „kako bi bili tu i kada se avalon ponovo upali"; ranije su se tad svi gasili): pamte se samo adresa, naslov, slika i dokle se
  stiglo, pa avalon kreće jednako brzo i ništa ne svira samo. Strana se učita tek kad se tab otvori, a YouTube snimak nastavi od iste sekunde. Ko avalon ugasi iz levog menija preko
  stranice, i ta stranica ostaje kao tab. „Forget history and sign-ins" briše i njih. Kod: `tabs.ts`.
- Sačuvana se ne odvodi na drugo mesto: drugi klip sa istog sajta (na primer iz pretrage) otvori se pored nje, a drugi sajt iz trake dođe preko nje, pa B vraća na nju.
- **Ko ode negde drugde u avalonu, nije ugasio** (Vuk, 2026-12-25: „kada se ide na home avalona nemoj da prestane sa reprodukcijom"): kućica i
  globus u traci, bilo koje mesto iz levog menija i Home sa telefona ostavljaju da svira sve, i YouTube. Gasi se iz levog menija. Kratak B sa prve
  strane i „Leave the browser" i dalje važe po pravilu iznad.
- Kratak B i dalje ide nazad.
- **Tabovi se vide pod pretragom** (Vuk, 2026-12-28: „mogu da se čuvaju ovako tabovi ispod pretrage", po slici): sve strane koje su ostale, i one što sviraju i
  one što čekaju, do tri u redu, poslednja ostavljena prva. Na svakoj je slika (ili znak sajta), naslov, „Paused on YouTube" ili adresa, i tanka linija dokle se
  stiglo. Kad nema nijedne, nema ni reda. **A** vraća na tu stranu kakva je ostavljena, a opcije imaju **Close YouTube** (ili kako se već sajt zove); kursor tada
  pređe na sledeći tab. Ono što svira ima i levi meni.
- **Pločica otvara sajt iznova, a tab vraća gde se stalo** (Vuk, 2026-12-28); tako i sa Home i iz levog menija. Drugi sajt dođe preko onog što svira, a taj svira dalje
  dok i novi nešto ne pusti: **čuje se samo ono što je poslednje krenulo**. Iz trake na stranici: Spotify preko YouTube-a, i nazad.
- Tab koji svira ne gasi se kad se izađe iz neke druge strane.
- **Y** bilo gde u avalonu pauzira sajt i pušta ga dalje. **Y je uvek za ono što se čuje** (Vuk, 2026-12-29: „sudaraju se plejeri, ne mogu da pauziram pesmu od igre jer onda odpauzira pesmu sa YT-a"): kad se
  sajt pauzira pa krene muzika igre, Y je od tad za muziku igre, a sajt se nastavlja iz levog menija. Sajt nastavlja samo gde ništa drugo ne svira, i na Home dok stoji zakačen
  (tamo Y radi ono što na njemu piše, i ako je u međuvremenu krenula muzika igre koja nije zakačena). Na strani igre u uglu je zato uvek njena muzika, a dok svira sajt u uglu nema ničega. **Držan B na YouTube on TV** isto ostavlja snimak da svira, a B na njegovom prvom ekranu ga gasi. Sopstvena muzika i sajt pauziraju jedno drugo; ambijent i muzika addona ćute dok
  sajt svira.
- Ućuti čim igra počne da se pokreće, u Steamovoj prodavnici i dok ide film, pa sam nastavi posle. Uspavljivanje ga pauzira, izlazak iz
  avalona ga gasi, a „Forget history and sign-ins" ga prvo zatvori.
- Slika se u pozadini ne crta, pa skoro ništa ne košta (oko 3 % jednog jezgra).
- Kod: stranica sama kaže šta svira (`page.js`), `leave`, `come_back`, `order` i `hush` u `pages.rs`, a za ekrane avalona
  `ui/src/lib/browser/playing.svelte.ts`.

**Početna strana**
- Pretraga gore, pod njom osam aplikacija: YouTube, YouTube Music, TikTok, Twitch, Netflix, Spotify, Instagram, Reddit.
- "My sites": šta god se doda iz menija ili zvezdom dok je stranica otvorena. Skida se dugmetom opcija ili zvezdom.
- Opcije na aplikaciji imaju i **Pin to home**: njena kocka stoji pored Home.
- **Touchpad** (Vuk, 2026-12-24): prst na njemu donese isti kursor kao na stranicama. Na čemu je, to je izabrano; dodir ili pritisak
  otvara, dva prsta pomeraju stranu. Krstić ga skloni i ide se kao i ranije.
- Opcije > "Forget history and sign-ins" briše sve posećeno i sve prijave, posle "Are you sure?".

**Na stranici**
- LS pomera kursor, A je klik (drži se za prevlačenje), RS skroluje. Krstić su strelice, pa radi u plejerima.
- **Pritisak na LS je klik kao i A** (Vuk, 2026-12-24); A ostaje.
- **Klik uvek klikne** (Vuk, 2026-12-24: „kao da A ne reaguje uvek odmah"): kursor se posle 3,5 s skloni, a prvi pritisak ga je ranije samo
  vraćao. Sad i taj klikne tu gde je stajao. Ruka pri pritisku nikad nije mirna: prvih 0,22 s i prvih 1,8vh se ne pomera ništa, pa tek
  onda prevlači; pritisak na stik ili touchpad klikne tamo gde je kursor bio trenutak ranije.
- **RS ide u jednom smeru** (Vuk, 2026-12-24): gore i dole je pravo gore i dole, pa ga polica koja ide ustranu ne uhvati ni kad je palac
  kos. Ustranu ide tek kad se jasno povuče levo ili desno.
- **Skrol je gladak u sva četiri smera** (Vuk, 2026-12-24: „levo desno idalje secka", „kada dođe do granice da se glatko i lepo završi", „oba
  treba da budu maksimalno dobra"): stikom i sa dva prsta strana krene blago, ide ravnomerno i blago stane, i na kraju police ili strane, gde
  mirno stoji. Seckalo je zbog avalona, ne zbog touchpada: svaki korak je stranici bio poseban skrol, pa su je police vraćale nazad, a na kraju
  je poskakivala. Sad joj skrol stiže kao sa pravog točkića, jedan pokret od početka do kraja, i ona ga sama izravna.
- Kad se iz skrola dole odmah skrene ustranu, prvo se strana smiri, pa krene polica (oko četvrt sekunde; iz police na dole do pola
  sekunde). Bez toga bi polica stajala dok god se drži stik. Kod: `stage.rs`, `Wheel` i `scroll` u `pages.rs`.
- X pauza, LB i RB 10 sekundi nazad i napred, pritisak na RS ceo ekran.
- **Veličina stranice** (Vuk, 2026-12-24: LT i RT se pritiskaju slučajno): **drži se Y**, pa LT i RT smanjuju i povećavaju. Dok se drži, dole
  piše kolika je. Sami LT i RT ne rade ništa. Y pušten odmah i dalje radi svoje.
- Ono što se podešava klizačem (jačina na YouTube Music) RS ne dira, samo se prevlači kursorom (Vuk, 2026-12-24).
- **Traka** (Vuk, 2026-12-24): sleva strelice nazad i napred (blede kad nema kuda), pa **kućica**, koja vraća na Home avalona,
  i **globus**, koji vraća na početnu stranu browsera (Vuk, 2026-12-25; ranije je kućica bila za početnu browsera); pa ime strane, a klik na njega otvara Search or address.
  Desno su bookmarkovi: osam aplikacija kao **beli znaci, bez boja i kocki** (Vuk, 2026-12-24: „jednobojne jednostavne minimalisticke ikonice"), pa do šest sajtova sa „My sites", i **zvezda** koja stranu na kojoj si
  doda ili skine. Kursor ulazi u traku kao i u stranu; pod znakom na kom stoji piše kako se zove. Na drugi sajt se tako ide jednim klikom,
  bez izlaska na početnu stranu. Na džojstiku B i dalje ide nazad. Kod: `Bar.svelte`.
- **Y je pretraga sajta na kom si** (Vuk, 2026-12-24): na YouTube-u YouTube-ova, na Spotify Spotify-eva, u njihovom polju i sa njihovim
  predlozima. Ako sajt svoje polje krije iza dugmeta, avalon ga otvori; ako pretragu nema, avalonovo polje traži samo na tom sajtu (preko
  Google-a). Za drugi sajt se ide kroz meni, Search or address, ili kroz traku.
- **Kursor se pojavi jednom, kad je sajt tu** (Vuk, 2026-12-28: „pojavi se pa se ugasi i tako par puta”): dok se sajt otvara i dok se iz njega izlazi, kursora nema.
- **B u pretrazi zatvara samo pretragu** (Vuk, 2026-12-24): i tastaturu i predloge sajta. Tek sledeći B ide nazad.
- Menu dugme meni, View levi meni avalona. B izlazi iz celog ekrana, pa ide nazad, pa sa prve strane u browser avalona. Držan izlazi odmah.
- Stranica je široka kao na 1440 tačaka, da se čita sa kauča. Kursor se skloni kad miruje.
- Windows-ov kursor je sakriven dok je stranica otvorena (sama stranica ga je crtala preko avalona), a vrati se kad se izađe
  (Vuk, 2026-12-21). Pravi miš i dalje radi: pomera avalonov kursor.
- **Kursor** je okrugao (Vuk, 2026-12-21: premium, ne sci-fi): beo krug kao biser, sa mekom senkom i tankom tamnom ivicom, da
  se vidi i na beloj strani. Pritiska sredinom. Na linku se raširi i malo se vidi kroz njega, nad tekstom se skupi u
  tanku crtu, a na klik se blago utisne.
- Liste (`select`) i pitanja stranice se otvaraju kao avalonovi meniji.
- Prozor koji otvori link dolazi preko prethodnog i B ga zatvara. Prozor koji niko nije tražio se ne otvara.
- Stranice nemaju kameru, mikrofon, lokaciju ni obaveštenja, ne skidaju fajlove i ne pokreću druge programe.

**YouTube on TV** (Vuk, 2026-12-23: „avalonu mnogo lepše stoji onaj običan sa našom tastaturom”)
- Početno isključen. Ko ga hoće, upali ga u Settings > Media > **YouTube on TV** i dobije njegovu pločicu, devetu, odmah iza običnog.
  Kad se isključi, nestane i iz predloga u pretrazi i sa Home ako je bio zakačen (i ne zauzima mesto); kad se upali, vrati se.
- To je YouTube kakav je na televizorima i konzolama (youtube.com/tv), svoja pločica pored običnog. YouTube ga daje samo
  televizorima, pa mu se avalon tu predstavlja kao PS4 (sa drugim predstavljanjima je najviše 720p, sa ovim do 4K). Važi samo za tu
  stranu i za prijavu sa nje; sve ostalo i dalje vidi običan browser.
- Strana ima ceo ekran, bez trake i bez kursora, a džojstik je daljinski: krstić i LS idu, A bira (drži se za njihov meni),
  X pauza, LB i RB 10 sekundi, Y avalonova pretraga, Menu dugme meni, View levi meni avalona.
- **B** ide nazad u njihovoj strani, a sa njenog prvog ekrana izlazi u browser avalona (Vuk, 2026-12-23): strana tada sama traži
  da se zatvori. Sa njihove početne B prvo otvori njihov meni sa strane, kao na televizoru. **Držanje B izlazi** odakle god. Prvih 7
  sekundi to piše dole desno.
- uBlock i tu skida reklame pre snimaka (provereno 2026-12-23, bez prijave), ali takav snimak onda čeka oko 8 do 10 sekundi na crnom,
  a na njihovoj početnoj ostaje poneka pločica „Sponsored".
- Kod: `ui/src/lib/browser/remote.ts`, `is_for_tv` i `dress` u `pages.rs`. WebView2 novo predstavljanje primeni tek na sledeći
  zahtev, a isti zahtev dvaput zaredom ne šalje; zato se postavlja pre nego što se strana zatraži.

**Tastatura**
- QWERTY za dva palca (Vuk, 2026-12-21): svaki stik ima svoju polovinu i svoj krug koji stoji na njenoj sredini (D i K).
  Koliko se stik nagne, toliko krug ode na tu stranu (do kraja je krajnji taster), a kad se pusti, meko se vrati u sredinu.
- Krug u mirovanju je tamno staklo sa belom ivicom, a kad se stik nagne postane beo. Na njemu piše slovo koje pokriva.
- LT i RT (ili pritisak na stik) kucaju slovo pod svojim krugom: krug se utisne i od njega ode prsten. A kuca onim koji se zadnji pomerio.
- **Krstić ne ide po tasterima** (Vuk, 2026-12-24): gore i dole ide samo kroz ono što se predlaže (tada se krugovi sklone, a A bira predlog),
  a levo i desno kroz tekst. Čim se palac pomeri, A opet kuca. Važi svuda gde je ova tastatura, i u pretrazi celog avalona.
- **RB (R1) briše** (Vuk, 2026-12-24: intuitivnije od X, odnosno kvadrata), Y razmak, LB velika slova (dvaput: stalno), X znakovi, Menu dugme Enter, B zatvara. Kroz tekst se ide
  tasterima < i > pored razmaka.
- **Dolazi lagano** (Vuk, 2026-12-24: otvaranje mu je bilo previše naglo, i sa strane i iz browsera; hoće "lepo prefinjeno lagano kao i
  ostatak avalona"): tastatura, polje za pretragu i zatamnjenje iza njih izrone zajedno, malo odozdo, za 650 ms (šablon Površina u motion.ts),
  a odu za 320 ms, takođe zajedno (Vuk, 2026-12-28: tastatura je pri izlasku „samo secnula”). Kuca se odmah, ne čeka se kraj. Tek kad tastatura stigne, stranica se skupi, i polako dođe do polja.
- Dolazi sama kad se klikne u polje; stranica se skupi iznad nje. Sa pravom tastaturom se ne crta, samo se kuca.

## Media

Mali multimedijalni centar: filmovi, serije, muzika i snimci sa računara. Ulaz: kocka Media na Home ili View meni >
Media. Kod: `crates/avalon-media`, `src-tauri/src/media.rs` i `film`, `ui/src/lib/media` i `film`,
`views/Media.svelte`.

**Biblioteka**
- Gleda **samo u foldere koje korisnik sam doda** (Vuk, 2026-12-21; ranije je sam gledao u Music i Videos, pa je bilo krša).
  Avalon nijedan fajl ne menja i ne briše.
- **Četiri dela: Films, Series, Music i Videos, i svaki ima svoje foldere** (Vuk, 2026-12-22). Folder dodat u Films vidi se samo
  u Films, i tako za svaki. Isti folder može da se doda u više delova, pa svaki iz njega uzme svoje: ako su filmovi i serije
  zajedno, doda se i u Films i u Series. Epizode u folderu koji je samo u Films se ne prikazuju, a spisak foldera kaže koliko
  ih je i da folder treba dodati u Series; isto tako u Series ono što po imenu nije epizoda.
- U folderu snimaka sve je snimak. Ako je jedan folder u drugom, važi samo ono gde je dodat unutrašnji. Uzorci, trejleri i
  dodaci uz film se preskaču.
- Folderi dodati pre ove podele ostaju u delu za koji su dodati. Folder filmova u kome je bilo i epizoda sam se doda i u
  Series (i obrnuto), da ništa ne nestane.
- Folder se bira u avalonu, gamepadom, a ne u Windows-ovom prozoru: A otvara, B ide nazad. Bira se više
  njih odjednom, kao slike u galeriji telefona (Vuk, 2026-12-23): X stavi kvačicu na kraj reda ili je skine, kvačice ostaju
  dok se ide kroz foldere, a dugme Menu dodaje sve označene i kaže koliko ih je. Folder u označenom folderu već ide sa njim.
  Prvi red u folderu označava ceo taj folder. Što je već dodato ima kvačicu i piše „Added”. B na početku prvo skida oznake,
  pa tek onda izlazi. Svi dodati se pregledaju zajedno, jednom.
- Folder čiji disk nije priključen ostaje na spisku kao "Not connected", a njegovi filmovi se ne zaboravljaju.
- **Sakrivanje** (opcije na stavci > Hide): film, serija, album, snimak ili ceo folder snimaka. Ništa se ne briše, a vraća se
  u Settings > Media > Hidden. Folderi svakog dela su u opcijama u tom delu i u Settings > Media (Film folders, Series folders,
  Music folders, Video folders).
- Epizoda se prepoznaje po oznaci (S01E02, 1x02, "Ime - 05"). Snimci su po folderima; mala slika im je ona koju pravi Windows.
- Posteri, opisi, ocene i imena epizoda dolaze sa Cinemeta, bez ključa i naloga. Pita se samo za naslov filma ili serije,
  nikad za snimke i muziku. Gasi se u Settings > Media > "Details from the internet".
- Muzika ide po albumima iz oznaka u fajlovima, sa omotima. Kad ima više albuma, prvi je "All songs".

**Ekran**
- LB i RB: **Start**, pa Films, Series, Music i Videos, uvek svi (Vuk, 2026-12-21: Music se nije video dok nema foldera). Vrsta za
  koju još nema foldera to i kaže, a A odmah bira folder za nju. Otvara se tamo gde je ostavljen. B iz dela vraća na Start, na
  njegovu karticu, a sa Starta na Home.
- Prelaz između tabova: izabrano ime naraste i posvetli, ostala se skupe i pomere, a sadržaj blago uklizi sa te strane.
  Nema crte ispod imena (Vuk, 2026-12-21: crta je izgledala jeftino).
- **Start** prvo pokazuje četiri dela kao četiri velike kartice, sa tim koliko čega ima i koliko je foldera, ili "No folder yet"
  (Vuk, 2026-12-22); A ulazi u deo. One su uvek tu. Ispod su redovi: Continue watching (filmovi, serije i snimci zajedno, poslednji gledan prvi; A odmah nastavlja), New
  films, New series, Music, New videos i folderi snimaka koje korisnik stavi na Start.
- **X** (Space) otvara **View**, panel sa desne strane, a promene se odmah vide iza njega. Na Startu: koji redovi se vide i
  kojim redom (X pa gore i dole pomera). Na ostalima: šta se vidi (sve, negledano ili žanr), redosled, veličina, i za filmove
  i serije oblik (posteri ili široke slike). Pozadina može da se ugasi. Svaki tab pamti svoje.
- Pozadina je slika izabranog filma ili serije, kad kursor malo stane; dok se leti kroz filmove ne menja se.
- Pogledano ima kvačicu, započeto traku pri dnu slike.
- Film i serija imaju svoju stranu, sa nacrtanim logom. Serija se otvara na epizodi koja je na redu; LB i RB menjaju sezonu.
- Opcije: od početka, gledano ili negledano (i cela sezona), Hide, folder snimaka na Start, folderi tog dela.

**Film**
- Pušta ga VLC-ov pogon (libVLC) iz VLC-a koji je već na računaru, pa radi svaki format; avalon ga ne nosi sa sobom. Bez
  VLC-a izađe pitanje koje vodi na videolan.org.
- Kao browser: dole prozor sa slikom, preko njega providan prozor avalona. Dok film ide, avalon iza njega miruje.
- A pauza, levo i desno 10 sekundi, LB i RB minut, gore i dole jačina (svoja, ne menja jačinu avalona), Y titlovi,
  Menu dugme meni (titlovi, jezik, Picture and sound, sledeća epizoda, od početka), View levi meni avalona, B izlazi.
- **Touchpad u filmu** (Vuk, 2026-12-24): prst levo i desno vodi kroz film (ceo touchpad je dva minuta), gore i dole menja jačinu, pritisak
  je pauza. Dok se ne pritisne spava, kao svuda, i taj pritisak samo pokaže vremensku liniju. I budnom prvi dodir samo pokaže vremensku liniju, a tek sledeći nešto menja. Dodir dok se
  linija vidi je pauza.
- **Picture and sound** je isti panel kao View, a promene se odmah vide na filmu: brzina (0,5 do 2, glas ostaje iste visine),
  slika (cela, preko celog ekrana, razvučena), veličina titlova, titlovi na tamnoj podlozi, titlovi i zvuk ranije ili kasnije,
  i da li sledeća epizoda ide sama. Slika i izgled titlova se pamte za sve filmove; brzina i kašnjenja važe samo dok se gleda.
- Avalon pamti poslednji izabrani jezik zvuka i titlova (i to da su titlovi ugašeni), pa ih sam izabere u sledećem filmu.
- **Skip intro** (Vuk, 2026-12-23): dok ide uvodna špica serije, dole desno je dugme "Skip intro" i A skoči na njen kraj (X i dalje
  pauzira). Samo se pokaže prvih 12 s, posle kad god se vidi vremenska linija. avalon špicu nađe sam: prvih 10 minuta svake
  epizode pretvori u otiske zvuka i traži najduži deo (14 do 140 s) koji je isti u susednim epizodama iste sezone, kao Intro
  Skipper. To radi dok 40 s niko ništa ne dira i nema ni igre ni filma, i na prvi dodir stane. Sluša samo serije koje se gledaju,
  i u njima poslednju gledanu epizodu, onu pre nje i dve posle; ostatak diska ne dira, da se stari disk ne muči (2026-12-23).
  Epizoda koja se ne pročita za minut se preskoči. Pamti se u kešu, ništa ne ide na internet. Ako špica nije nađena, dugmeta nema.
  (Kod: `intros.rs`, `sound.rs`)
- Titlovi se nađu sami ako su pored filma ili u njemu. Film nastavlja tamo gde je stao, ekran se ne gasi dok ide.
- **Kino karta** (Vuk, 2026-12-23): svaki film odgledan do kraja ostavi pocepanu kartu, sa posterom, imenom, datumom, vremenom i
  brojem. Kad se vratiš iz filma, karta se pocepa pred tobom, pa ode u kutiju kod ostalih. Kutija je u opcijama u Films
  (Cinema tickets): karte stoje jedna iza druge, poslednja napred, a levo i desno se listaju. Options: "Throw the ticket away".
  Film gledan ponovo dobija novu kartu. Epizode i svoji snimci je nemaju, ni film samo označen kao gledan. Karte ostaju i kad se
  film obriše sa diska, i u backup-u su.
- Posle epizode ide sledeća za 8 sekundi (može da se ugasi); A odmah, B izlazi.

**Muzika**
- Svira u istom plejeru kao i Game Music, i ide dalje svuda po avalonu. X je mešano.
- Dok svira svoja muzika, Game Music ćuti. Plejer mu se vraća kad se red završi, ili kad je pauzirana a izabere se druga igra; red pesama tada čeka u levom meniju.
- Stane kad krene igra ili film, pa nastavi posle.

- Slika filma ili serije iza Medije nema svoj izlazak kad se odlazi sa ekrana: ide zajedno sa njim, a tema je iza odmah tu
  (2026-12-23; inače ceo ekran stoji dok se slika ne izgubi, pa nestane odjednom).

## Game Music

Muzika igre dok je ta igra izabrana. Bio je addon (Needle), a od 2026-12-24 je deo avalona (Vuk: "ne želim da bude više
addon, želim da bude ugrađeno u avalon pod nazivom game music").

- **Pesme ne dolaze uz avalon, nikad.** Ovo je samo plejer koji pušta izabrane pesme dok je korisnik na nekoj igri; svako ubacuje
  svoje. Zato je i u Steam verziji.
- **Folderi:** avalon sam napravi folder za svaku instaliranu igru, sa njenim imenom, a u njemu `theme`, `soundtrack` i
  `user tracks`. Igra koja već ima folder (bilo kako napisan) ga zadržava. Stoje u `game-music` u avalonovom folderu sa podacima.
- **Settings > Audio > Game Music:** prekidač, a dok je upaljen i: Your songs (otvori folder), Theme songs, Soundtrack, User tracks, Shuffle
  (ugašen na početku) i Corner player.
- **Kako svira:** prvo theme pesme, pa soundtrack, pa user tracks (svako po imenu), pa ukrug; Shuffle meša sve, iznova svaki put.
  Muzika se pojača za 1,5 s kad se igra izabere, a ode za 1 s; puna jačina je 40%, a jačina plejera je deo nje. Pesme idu jedna za
  drugom bez pauze: tišina na početku i kraju fajla se preskače (fajlovi duži od 15 minuta sviraju kakvi jesu). Promena podešavanja
  pusti pesmu koja svira da završi.
- Ćuti dok igra radi, dok avalon nije napred i dok svira svoja muzika ili sajt, pa nastavi gde je stala. Pesme dodate u međuvremenu
  se nađu kad se avalon vrati napred.
- **Ko je imao Needle** zadržava sve: pesme iz avalonovog foldera se premeste na novo mesto, a ko je Needle pokretao iz svog foldera,
  pesme mu ostaju tu gde jesu. Podešavanja se prenesu jednom. Nijedna pesma se ne briše.
- Pesme nisu u backup-u (mogu da budu velike), podešavanja jesu.

## Addoni

- avalon ima addone. Addon je folder sa `addon.json` (ime, autor, verzija, opis),
  ikonicom (kvadrat), banerom (široki, 4:1) i kodom (`main.js`). Uputstvo za pravljenje
  je u `ADDONS.md`. Svaki addon izgleda isto lepo u manageru bez dizajniranja.
- **Addon manager:** kategorija Addons u Settings (slagalica: telo
  slagalice je kvadrat, pinovi izlaze van njega). Unutra su addoni jedan ispod drugog,
  u dugim pravougaonicima: baner iza, ikonica, ime, autor i verzija, opis. Izabran
  pravougaonik se blago uveća na sve strane, kao izabrana igra. Desno je pill prekidač kao na
  telefonu (upaljen: beo, crna kuglica desno) i dugme sa tri crte za opcije: "Open folder"
  (ikonica foldera) i "Uninstall" (ikonica kante, crven bar sa
  belim slovima; A pita **"Are you sure?"**, drugo A briše, B samo odustane) (Vuk, 2026-12-10). Ugašen addon je
  zatamnjen. Prvi red je "Install addon": "From the internet" (za sada "Coming soon") i "From this computer".
  Gore/dole bira red, levo/desno prekidač ili opcije, **A** izvršava, **B** nazad. Na
  prekidaču uputstvo kaže samo "Toggle".
- Prekidač deluje teško ali premium: jedan miran pokret (520 ms, mek početak i dug tih kraj).
  Pill se blago utisne dok kuglica klizi preko i na pola puta se malo izduži; prekidač se
  pali uporedo sa kretanjem. Bez zastajanja, bez prstena.
- Pill prekidač je jedini zaobljen element u avalonu (izuzetak od pravila oštrih ivica).
- Addon radi u nevidljivom prozorčetu od jednog piksela unutar ekrana, nikad sakrivenom: sakrivenom
  browser pušta tajmere samo jednom u sekundi, pa muzika skače umesto da se stiša, a pesme kasne
  (popravljeno: Vuk, 2026-12-15). Addon sme i da čita bajtove svojih fajlova.
- Svaki addon radi zatvoren (sandbox): ne može da dira avalon, disk ni internet, samo
  svoje fajlove. Sa avalonom priča preko API-ja: koja je igra izabrana, da li je avalon
  u prvom planu, spisak fajlova u svom folderu.
- Dok se razvija (open.bat), instalacija addona ga povezuje sa njegovim folderom umesto
  kopiranja, pa se izmene vide posle restarta.
- **Steam verzija nema addone uopšte**, ni addon manager (`npm run build:steam`). Sav
  kod addona je odvojen (`crates/avalon-addons`, `src-tauri/src/addons`, `ui/src/addons`)
  i lako se uklanja.
- **Podešavanja addona:** addon u `addon.json` navede svoja podešavanja (za sada samo
  prekidač), svako sa svojim simbolom (`icon`, slika iz foldera addona). avalon ih nacrta
  na vrhu menija sa tri crte, iznad Open folder i Uninstall, kao red kvadratića sa
  simbolima, bez pill prekidača: ugašen je tanka bela linija i beo simbol, upaljen je ceo
  beo sa crnim simbolom (prelaz je mek). Levo/desno bira kvadratić (izabran je malo veći),
  ispod reda piše ime izabranog; **A** ga menja, meni ostaje otvoren. Bez simbola avalon
  nacrta dva klizača (Vuk, 2026-12-10). avalon čuva vrednost (`addons.json`) i odmah je javlja addonu.
- avalon ne zna ništa o pojedinačnim addonima: nijedan addon (ni njegovo ime, folderi ni
  pravila) se ne pominje u avalonovom kodu. Svaki addon je svoj projekat
  sa svojim dogovorima (Vuk, 2026-12-10).
- Nijedan addon ne dolazi uz avalon. Za sada postoje **PS Collection** i **Bounce** (klasičan čuvar ekrana, 2026-12-28), svaki u svom folderu, i ne objavljuju se.

## Zvuk

- Svi zvukovi su originalni, napravljeni kodom (bez licenci), i moraju delovati premium:
  tihi, mekani, "stakleni", kao meni konzole.
- Ulazak u ekran (Library, Settings, Addons) i izlazak iz njega imaju svoj mek,
  dubok zvuk (dah vazduha i topla kvinta), bez zvonaca. Zvonca su samo za A i B unutar ekrana.
- Zvuk imaju: pomeranje kursora, A, B, otvaranje i zatvaranje menija, prekidač,
  dodavanje i uklanjanje igre, pokretanje igre, udarac u kraj reda, okretanje lista uputstva,
  paljenje i gašenje.
- **Ambijent:** spora, tiha podloga napravljena kodom, deo avalon teme. Svira svuda, i dok se ide
  kroz omote igara i na strani igre, kad god ne svira druga muzika. Kad krene muzika igre, ambijent se
  nežno povuče, a vrati se kad ona stane (Vuk, 2026-12-15).
- Sve se utiša dok igra radi ili kad avalon nije u prvom planu. Muzika (ambijent i plejer) se povuče već čim igra krene da
  se pali, a vrati se kad avalon opet dođe napred (Vuk, 2026-12-16). avalon to zna sam, ne oslanja se na to šta mu Windows
  javi o fokusu.
- **avalon volume** (Vuk, 2026-12-15; do 2026-12-29 Total volume): Settings > Audio, jačina svega što avalon pušta zajedno
  (zvukovi, ambijent i muzika iz plejera); ostale jačine su ispod nje. Početno 100%. Jačinu igara ne dira.
- **Džojstici** (Vuk, 2026-12-23): sve ih čita Rust kroz **SDL** (`crates/avalon-pads`, ugrađen u avalon, bez dodatnih
  fajlova), svaki zasebno, a stranici javlja samo kad se nešto promeni. Zato glavno dugme radi isto na svakom (Xbox, PS,
  Steam), i preko igre. Pregledač ih više ne čita.
  DualSense preko Bluetooth-a ima dva načina rada: običan, koji svaka igra vidi, i pun (svetlo, vibracija, baterija,
  touchpad), posle kog ga neke starije igre ne vide dok se ne ugasi i upali. avalon ga sam ne prebacuje u pun, nego tek kad se
  u Settings > Controls upali **Full PlayStation controller over Bluetooth** (početno ugašeno, dok se ne proba sa starim
  igrama). Ako ga je Steam već prebacio, ili je na kablu, sve radi i bez toga. Džojstik koji se ugasi i upali usred igre
  ostaje običan dok se avalon ne vrati napred, da ga igra vidi.
  **Novi Steam Controller** radi kao običan džojstik (dugmići kao na Xboxu), kablom, preko svog prijemnika i Bluetooth-a, i kad
  Steam nije upaljen. Dok Steam radi, on od svakog pritiska pravi i taster; avalon taj taster prepozna i ne računa ga
  (`steam-keys.ts`), pa jedan pritisak ostaje jedan.
- **Uparivanje džojstika** (Vuk, 2026-12-23): Settings > Controls > **Pair a controller** otvara ekran (2026-12-24, ranije meni bez
  ičega što se kreće): DualSense i Xbox džojstik, na kojima svetlucaju dugmići koji se drže. Kad se neki nađe, dođe u sredinu i
  svetlo mu trepće kao na pravom; kad je uparen, zasija bojom kojom će svetleti i linija ispod se napuni. Dok se bilo šta čeka,
  niz liniju ide svetlo, isto kao dok se strana u Browseru učitava. Dok je ekran otvoren, avalon traži i sam uparuje svaki džojstik koji to traži (taj džojstik još ne može ništa da
  pritisne). Ako je Bluetooth ugašen, tu je Turn Bluetooth on. Džojstik koji je već bio uparen, a ne povezuje se (na primer posle
  drugog računara), avalon ne dira sam nego ponudi "Pair ... again". Ništa osim džojstika se ne uparuje. Na Linuxu isto preko
  `bluetoothctl`; na Macu se otvore sistemska podešavanja, jer drugačije ne može.
- **Svetlo džojstika** (Vuk, 2026-12-23): DualSense (i DualShock 4) svetli bojom teme, a na igri (izabrana, otvorena ili se
  pali) njenom bojom, prvom pravom bojom iz njene palete. Kad se **koriste** dva ili više, svaki svetli bojom svog kursora
  (vidi **Kursor za svaki kontroler**; ranije plava, crvena, zelena, roze). Džojstik koji je samo upaljen, a niko ga ne dira, ne računa se (2026-12-24): broji se tek kad se nešto na njemu
  pritisne otkad je poslednji džojstik stigao, i dok ga ne ostave na minut dok se drugi koristi. Ranije je uz novi DualSense bio
  upaljen i Xbox kojim je uparen, pa je svetlo ostajalo plavo ili crveno i nije pratilo ni igre ni svoju boju. Menja se tek kad se na igri stane. Settings > Controls > **Controller light** otvara ekran
  sa crtežom džojstika: Off, Theme and games, ili **My own** (Vuk, 2026-12-23), gde se svoja boja meša sa tri trake (nijansa,
  jačina, osvetljenost), a džojstik u ruci odmah svetli njom. Svoja boja važi svuda, i na igrama; sa dva džojstika opet boje igrača.
  Na istom ekranu su i **bele lampice ispod touchpada** (Vuk, 2026-12-24): Off (kao do sada), Player (koji je igrač, kao na PlayStationu),
  Battery (pet lampica, pune se sleva) ili All on, i jačina Low, Medium, High. Samo DualSense ih ima; preko Bluetootha rade kad i svetlo, u punom režimu. **Adaptivnih okidača
  u avalonu nema nigde**, ni na tastaturi (Vuk, 2026-12-24); okidače DualSense-a avalon nikad ne dira.
- **Kursor za svaki kontroler** (Vuk, 2026-12-25): svaki kontroler ima svoj okvir u svojoj boji. Dok se igra jednim, sve je kao i
  do sada, samo svetlo (vidi **Izabrano stoji u svetlu**). Čim drugi kontroler nešto pritisne, pojavi se i njegov, a nestane minut pošto se poslednji put
  taknuo; svoje mesto pamti. Dok ih je više, u uglu svakog okvira piše čiji je (unutar okvira, jer iznad stoje naslovi).
  - **Gde:** na Home (kocke, Home i igre u redu) i u Library. Jedan od njih vodi: za njim idu pozadina, naslov i klizanje.
    Ostali se tiho kreću po onome što se vidi, a okreću i kutije na polici (može ih biti okrenuto više). Ko uradi bilo šta drugo
    (otvori igru, Options, ode tamo gde ekran mora da klizne) preuzme vođstvo, a onaj pre njega ostane gde je bio. U menijima, na
    strani igre i svuda gde je kursor jedan, njime upravljaju svi, a na njemu je boja onoga ko ga je poslednji pomerio.
  - **Boje** redom kojim se igrači jave: bela, narandžasta, tirkizna, zelena, pa roze, crvena, ljubičasta, žuta. **Izgled okvira**:
    Line (deblja i punija linija nego kad je kontroler bez boje, da se boja vidi), Glow, Corners.
  - **Settings > Controls > Controllers**: za svaki kontroler ime (do 16 slova), boja, okvir i da li mu i svetlo prati boju
    (samo PlayStation kontroleri), sa slikom kako to izgleda. LB / RB ide na drugi kontroler. Boja koju je drugi uzeo se preskače.
    **Only with others** (Vuk, 2026-12-27: „glupo mi je kad sam sam"): uključeno, dok je to jedini povezan kontroler nema ni boje, ni
    izgleda okvira, ni boje na biseru touchpada, samo obično belo svetlo na izabranom; čim se poveže još jedan (ili telefon kao igrač), sve se
    vrati. Početno je ugašeno, a svetlo na samom džojstiku ne dira (ono ima svoj prekidač).
    **I oni koji nisu povezani su tu, u sivom** (Vuk, 2026-12-29): svaki koji je bio povezan otkad to postoji ostaje u spisku sa „Not connected", pa mu se ime,
    boja i ostalo menjaju i bez paljenja. **Dugme sa tri crte: Hide** (Vuk: „ako neka aplikacija simulira kontroler") sakrije ga svuda u avalonu: ne vidi se među
    baterijama, ne broji se kao igrač, ne pomera kursor. Ostaje samo ovde, na dnu spiska kao „Hidden", i isto dugme ga vraća (**Show again**). Igre ga i dalje vide.
    Jedini povezan ne može da se sakrije, a sakriven koji je jedini povezan proradi čim se na njemu nešto pritisne: tako niko ne ostane bez kontrolera ako
    pravi i izmišljen nose isto ime (Xbox 360 kontroleri nemaju svoj broj, pa se pamte po imenu). Uz ime i boju se pamti i koji je model (`was` u `cursors.svelte.ts`).
    Pamti se za svaki kontroler zauvek, po njegovom serijskom broju (čuva se samo otisak, ne broj). Izabrana boja važi i kad je
    kontroler sam, i za okvir i za svetlo; bela je kao da ništa nije izabrano. Kutija dobije okvir samo kad je u boji ili kad ih je više.
- **Telefon kao daljinski** (Vuk, 2026-12-25): kamerom se pročita kod sa TV-a i u telefonu se otvori strana koju daje sam avalon. Ništa
  se ne instalira na telefon i ništa ne ide van kuće. **Settings > Controls > Phone as a remote**: na početku je ugašeno, uključi se
  jednom (Windows tad jednom pita da li avalon sme na mrežu), posle toga su tu kod, New code, Turn off i spisak povezanih telefona.
  Ko je kod jednom pročitao ulazi i sledeći put sam; **New code** izbaci sve dotadašnje.
  - **Telefon sam pokaže ono što TV-u treba**, bez biranja:
    - na policama i u menijima polje po kom se prevlači (dodir otvara, zadržan prst ide dalje), Back, Home, Options, pretraga i jačina;
    - kad se na TV-u nešto kuca, tastatura telefona, a TV se popunjava dok se kuca;
    - u Browseru jedan prst pomera kursor, dva skroluju, dodir klikne, uz nazad, napred, osveži i tastaturu;
    - uz film i muziku slika, traka kroz koju se premotava, −10, pauza, +30 (za muziku prethodna i sledeća), titl, jezik, sledeća epizoda i jačina;
    - dok se igra: koliko se već igra, baterije kontrolera, uputstvo (otvori se na telefonu), Pause game, Quit game (pita još jednom) i jačina.
    Dugme gore levo vodi sa filma ili igre na polje za prevlačenje i nazad.
  - **Još jedan igrač:** dugme gore desno da telefonu svoj kursor na Home i u Library, u svojoj boji i sa imenom, kao da je kontroler
    (krstić, A, B, Options, Leave). Dok to ne uradi, telefon pomera isti kursor kao i kontroler u ruci. Za same igre telefon nije kontroler.
  - **Bezbednost:** avalon sluša samo na kućnoj mreži (port od 47800 do 47809), a bez ključa iz koda strana ne radi ništa.
    Veza nije šifrovana, pa lozinke ne treba kucati preko telefona na tuđoj mreži. Dok je ugašeno, ne sluša ništa.
- **Baterija džojstika** (Vuk, 2026-12-28): svaki džojstik je sam svoja baterija. Nacrtan je kakav jeste spreda (DualSense sa PS5 ili Xbox
  Series, po merama pravih, bez znakova proizvođača), linijom, a ispunjen sleva onoliko koliko je pun; dugmići su u punom delu izrezani, a u praznom nacrtani. U boji je svog kursora
  (bela ako je nema), na 20% i manje ceo crven, a dok se puni na njemu je munja. Koji bateriju ne javlja ostaje samo linija. **Procenti** pored
  njega su izbor u Settings > Controls (Battery percentage), početno isključeni. Stoji uvek u vrhu View menija, po sredini, bio jedan ili više
  njih (Vuk, 2026-12-29), i u uglu overlaya, svi povezani jedan do
  drugog, a na Home (ispred sata) samo onaj koji je pri kraju. Pita se na pola minuta, i to samo dok je avalon napred. DualSense preko
  Bluetooth-a je javlja samo u punom režimu. Isti crtež, sa više detalja, je na uparivanju i u Controller light: `padShapes.ts`.
  Isto su nacrtani i stariji (Vuk, 2026-12-29): DualShock 4, PS3, Xbox One i Xbox 360. Svaki ima svoj `PadModel`; gde se ne zna
  koji je, crta se najnoviji iz porodice. Onaj koji je ranije bio povezan, a sada nije, stoji u sivim linijama, bez baterije (`away`). Controller light crta onaj koji je u ruci (DualSense ili DualShock 4).
- **Vibracije:** uz svaki zvuk kontroler koji je poslednji korišćen diskretno zavibrira,
  kratko i lagano, različito za svaku radnju (najjače pri pokretanju igre). Prekidač
  zavibrira kad kuglica stigne. Nema vibracija dok se koristi tastatura ili avalon nije
  u prvom planu.
- Zvukovi i ambijent idu i u Steam verziju. Licencirana muzika iz igara ne ide nikad u
  avalon.

## Izgled

- Oštro i minimalistički.
- Pozadina izabrane igre preko celog ekrana, igre u redu na dnu ekrana.
- Omoti su uspravni (2:3), kao kutije diskova.
- Nigde nema zaobljenih ivica.
- **Izabrano stoji u svetlu** (Vuk, 2026-12-25: beli pravougaonik je "klot i jeftino i basic" i "previše upada u oči"). Okvira nema. Svetlo
  pada odozgo levo, kao na pločicama i planetama, isto svuda u avalonu:
  - **Lice se obasja u svojoj boji**: boje zasijaju jače, crno ostaje crno. Važi za omote, slike i pločice u boji.
  - **Tanka linija po samoj ivici** (0,24vh, unutar nje, bez razmaka), najjača gore levo, a dole desno skoro nestane.
  - **Meka senka** ga odvoji od pozadine, i malo poraste kao i do sada.
  - **Dok kursor stoji, svetlo živi** (Vuk, 2026-12-28: „deluje kao slika i nije živo", a da ne bude „kao slot aparat"): posle 0,9 s lampa iznad
    počne polako da se njiše, pa je linija najjača gore desno, pa opet gore levo, pa dole levo, i tako u krug za 14 s. Svetla nikad nema više
    nego dok stoji, ništa ne trči po ivici i ništa ne prelazi preko slike. Ko prolazi brzo, ne vidi ga. Njiše se samo ono poslednje izabrano,
    a dok avalona nema ili je mirni ekran, stoji. U kodu `lib/lamplight.ts`. Kod okvira Corners ga nema.
  - **Tamno staklo** (dugmad, redovi, kocke levog menija) obasja se iznutra bojom teme, iza teksta; na strani igre neutralno, da se
    boja teme ne meša sa slikom igre. Uninstall svetli crveno. Beli Play samo poraste i dobije mek beli sjaj.
  - Kontroler sa bojom daje liniji svoju boju i izgled (vidi **Kursor za svaki kontroler**).
  - U kodu je to jedna klasa, `.framed` (`app.css`), a `.pane` uz nju za tamno staklo. Novi ekran ne pravi svoj okvir.
- Font: Montserrat, ugrađen u aplikaciju.
- Neizabrane igre nisu zatamnjene, a ni neinstalirane.
- **Jezici** (Vuk, 2026-12-22): tekst je izvučen iz koda, **engleski** ostaje početni, prvi novi je **srpski** (latinica, ekavica, na „ti”).
  - Bira se u Settings > System > **Language**: spisak jezika, svaki pod svojim imenom, izabrani sa štiklom. Ekran se
    zatamni i avalon za par sekundi progovori novim jezikom, na istom redu u Settings, bez paljenja iz početka.
  - Prevedeno je sve što avalon sam kaže, i na meniju preko igre, u filmu i u browseru, i greške, datumi, brojevi
    (1.337, 4,2 GB) i Windowsovi prozori za izbor fajla. Ono što kaže Steam (imena, opisi, dostignuća, patch notes) ostaje kako jeste.
  - Imena igara, filmova i polica se ne menjaju po padežima: rečenica se pravi oko njih („u igri Hades”).
  - Tekstovi su u `ui/src/lib/lang`: po jedan fajl za svaki jezik. Nov tekst se nikad ne piše pravo u ekran, nego ovde, na oba
    jezika; ako u nekom jeziku fali, avalon ne može ni da se napravi. Nov jezik je nov fajl i jedan red u `index.ts`.
  - Addon može u `addon.json` (`languages`) da kaže svoj opis i imena podešavanja na drugom jeziku.
- Ime se svuda piše malim slovima: **avalon** (prozor, aplikacija, dokumenti).
- **Znak i ikonica** (Vuk, 2026-12-29): "Sečivo", A od dve oštrice i planeta između njih. Od 48 px naviše je 3D slika, do 40 px je posebna ravna sličica u istim bojama.
  To je ikonica programa i instalera; u samom avalonu znaka nema nigde.
- **avalon tema** (opcija "Magla"): tamno teget-plava pozadina sa tri velika meka
  svetla (plavo, cijan, ljubičasto) koja veoma sporo plutaju. Stoji iza svih ekrana:
  vidi se na početnom ekranu kad nije izabrana igra (kocke i Home), u
  Library iza omota, i na svim budućim ekranima. Pozadina igre je
  prekriva kad je igra izabrana. U Library omoti pri skrolovanju
  nestaju u providno ispod naslova, bez pune trake.
- Kad se sa igre pređe na pločicu bez igre, pozadina igre klizi i nestaje u temu,
  istim prelazom kao zamena pozadine.
- **Boje teme** (Vuk, 2026-12-10): ista slika (polje i tri meka svetla), samo u drugim bojama,
  da se sve slažu: **Avalon** (teget, početna), **Noir** (skoro crna sa srebrnim svetlom),
  **Crimson** (crvena), **Ember** (narandžasta), **Gold** (žuta), **Jade** (zelena), **Violet**
  (ljubičasta). Ostaje samo ovih sedam: pet tema od po dve boje je probano i izbačeno (Vuk, 2026-12-25). Bira se u Settings > Display > Theme; nova tema dođe preko stare za 650 ms, a
  svetla nastave da plutaju gde su bila.
- **Tema prati dan:** najsvetlija u 13 h, najtamnija u 1 h noću, meki talas između. Noć je
  crni sloj preko polja i svetala (do 45%), menja se svakog minuta tako sporo da se ne vidi.
  Scena (planete) nije zatamnjena.

## Duša

- **Scene:** ono što na temi prikazuje napredak u igrama je "scena", svaka u svom folderu
  (`ui/src/scenes/<ime>`). Bira se jednim redom u `ui/src/scenes/index.ts`, a uklanja se
  brisanjem foldera. Uključena je scena `space` (Svemir, opisana ispod), a stara svetla
  igara su sačuvana kao scena `lights`. Vrt je uklonjen zauvek.
- **Svemir (scena `space`):** sve igre koje imaš su svetleće sfere na nebu sa zvezdama
  (WebGL, jedno platno, crta se samo dok se vidi).
  - Nema pravog sunca ni planeta: svaka igra je savršena sfera koja sija i izgleda kao
    **kliker**: njene boje (do 4) idu u nepravilnim uvijenim trakama i mrljama, svaka
    široka koliko je ima, sa uskim mekim granicama, i mali stakleni odsjaj gore levo.
    Svaka igra ima svoj uvijeni raspored.
  - Boje su one po kojima se igra prepoznaje: čitaju se sa omota i loga zajedno (logo
    nosi 40% težine omota), kako ih oko vidi (OKLab). Žive boje vrede mnogo više od
    sivih, a skoro crna pozadina skoro ništa; pikseli se grupišu po sličnosti i
    najjače grupe postaju boje igre, svaka kakva jeste. Samo se tamne podignu da sijaju.
    Pročitane boje se pamte dok se omot ne promeni.
  - Veličina raste sa satima kao **zapremina**, ne prečnik: 8x više sati = 2x šira
    sfera, pa su veličine ujednačenije. Najigranija igra ima najjači sjaj oko sebe,
    ostale sve slabiji; neigrane gotovo bez sjaja.
  - **Klase po satima:** stotine (100 h+), desetine (10 h+), jedinice (1 h+), ispod sata
    (i neigrane). Najviša klasa koja postoji je klaster u sredini (najigranija igra u
    centru klastera, ostale zbijene oko nje bez dodirivanja). Svaku igru te klase kruže
    igre sledeće klase, njih sledeće, i tako do dna. Igre se dele roditeljima redom
    po satima. Oko jedne igre najbliže kruže one sa najviše sati: raspored zavisi samo od sati,
    nikad od toga šta je skoro igrano, pa se ne meša posle svake igre (Vuk, 2026-12-15); najviše
    6 orbita, preko toga igre dele orbitu ravnomerno razmaknute.
  - Orbite su tanke linije, svetlije iza tela; orbite premale na ekranu nestanu.
    Spojene igre (Merge stats) se ne vide posebno.
  - Istraživanje: gore sa pločice Home ili iz gornjeg reda kocki (i sa Settings),
    ne sa igre. Levi stik pomera, desni stik okreće scenu oko
    tačke u sredini pogleda (kao kamera: desno vodi kameru udesno) i naginje je gore-dole
    (gore = gleda se odozgo, od skoro ravno do skoro odozgo), LT udaljava / RT
    približava. Red se pri ulasku i nestajanju spušta polako (šablon Spuštanje), a
    prostor scene prati red istim tempom. Dok red još viri (ništa još nije pomereno), nazad vraća D-pad dole ili B,
    a još jedan D-pad gore skloni red skroz, isto kao prvi pokret scene (držan D-pad se ne ponavlja).
    Čim se bilo šta pomeri, zumira ili okrene, red na dnu skroz nestane (spusti se i
    izbledi), scena dobije ceo ekran, D-pad više ne radi ništa i nazad vodi samo B.
    Čim se uđe u istraživanje, gornja traka (sat, ime, avatar, pehar) nežno nestane, a kad
    red skroz ode, dole desno ostane samo uputstvo **B Back** (Vuk, 2026-12-10).
    Ulazak i izlazak su samo zoom (Vuk, 2026-12-25): raspored planeta se nikad ne menja, ni kad se odmah stisne B. Ranije su se
    lutalice pri izlasku premeštale sa jedne ivice na drugu.
    Tastatura: strelice, Q/E okretanje, R/F naginjanje, +/-; strelica dole vraća dok red viri. Imena i
    sati se vide tek kad se približi. Pri izlasku se okret vrati kraćim putem.
    **Imena** (Vuk, 2026-12-25): čim se zumom pređe granica pojave se do kraja, a kad se izađe nestanu do kraja; nikad ne ostanu na
    pola providna. Ime ostaje na svojoj strani planete dok god se vidi i klizi zajedno sa njom. Kad mu nešto zauzme mesto nestane, pa se
    vrati tamo gde ima mesta, a ne preskače. Donji desni ugao je slobodan zbog **B Back**.
  - Svemir se vidi i kreće čim se avalon otvori, i kad prozor još nema fokus (bez klika ili
    tastera); avalon pri prvom otvaranju sam uzme fokus. Odmara samo kad se iz avalona
    izađe u nešto drugo (igra, drugi prozor) (Vuk, 2026-12-15).
  - Paljenje avalona: svemir je tu od prvog trenutka, preko celog ekrana: dok se crno diže
    i ime se pojavljuje, svemir se prigušeno (oko 45%) vidi iza imena, da nema praznog
    čekanja. Kad ime ode, svemir se nežno upali do punog sjaja (1,6 s, mek početak i kraj),
    bez uletanja kamere. Kad stigne početni ekran (poslednjih
    0,6 s), donja traka gurne svemir gore na njegovo mesto. Izlazak je obrnuto: traka ode,
    svemir se spusti na ceo ekran i nežno nestane (1,25 s), pa "Exiting avalon" (Vuk, 2026-12-09).
    Isto i kad je pri izlasku izabrana igra: svemir se tada budi iza njene slike, pa i on
    dobije ceo ekran umesto da ostane zamrznut gore.
  - **Pehar** i broj Perfect igara stoje desno od avatara i blesnu jednom kad broj poraste.
  - **Vitrina sa peharima** (Vuk, 2026-12-23: prvi pehari su bili "previše nekako generično"; "da se inspektuje pa da se rotira",
    "da se trofej sakrije", i "glupo da može samo iz igrica"): svaka igra sa 100% ima **svoj pehar** u 3D. U držaču sa dve
    drške leži planeta te igre, ista kao u svemiru, pa nema dva ista; na crnom postolju je urezan njen logo.
    - **Metal** kaže koliko je redak njen najređi achievement: **srebro**, **zlato** kad ga ima manje od 5% igrača, **beli porcelan**
      ispod 1%. Procenti su Steamovi (javni, bez ključa); dok se za neku igru ne saznaju, pehar je srebrn.
    - **Police** su od stakla, po 6 pehara, poslednji osvojen je prvi. Izabran je veći, iza njega je svetlo i polako se okreće; ime
      igre i dan kad je završena pišu gore levo. Iza vitrine je svemir, zamućen kao iza Library.
    - **A uzima pehar u ruke:** desni (i levi) stik ili prst po touchpadu ga okreću, L2/R2 približavaju, L1/R1 idu na sledeći. A ga
      okrene i priđe da se pročita **poleđina**: dan, sati, broj achievementa, poslednji i najređi. Ispod postolja je redni broj
      (№ 1 je prvi osvojen). Dok ga niko ne dodirne, okreće se sam.
    - **Opcije:** Open game (stranica igre na achievementima) i **Hide trophy**. Sakriveni su iza male kartice na kraju poslednje
      police, odatle se vraćaju, i ne broje se gore desno.
    - **Ulaz** je **Trophies u View meniju**, sa svakog mesta. Dolazak na gore sa igre na Home-u je izbačen.
    - Spojene igre imaju jedan pehar, sakrivene igre nijedan. Pehare crta avalon sam (`lib/trophy/`), bez tuđe 3D biblioteke. U
      vitrini su slike nacrtane jednom, uživo se crta samo izabran, a kad se vitrina zatvori grafičkoj se sve vrati.
  - Između avatara i pehara: bela peščanik ikonica i ukupni sati svih igara koje nisu
    sakrivene (spojene igre se broje jednom), npr. "5,012 h" (Vuk, 2026-12-10).
- **Svetla igara (scena `lights`, sada isključena):** u temi za svaku igru iz reda na početnom ekranu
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
  nežno kliznu na nova mesta (Scena). U Library koriste ceo ekran.
  Mesto tačke zavisi od redosleda igre u redu, pokret je svoj za svaku igru. Nova
  igra ide na kraj, pa ostale tačke ostaju gde su; nova tačka se polako upali.
- **Gore sa pločice Home:** red ostaje spušten kao na Home, pozadina
  igre ustupi mesto temi, a uz svaku tačku piše ime igre i koliko je igrana ("128 h",
  "45 min", "Not played yet"). Tačke kliznu u oslobođeni prostor. Dole ili **B** vraća; levo/desno vraća i odmah
  pomera izbor dalje kroz red.
  Natpisi blizu desne ivice stoje levo od tačke. Prvo se red spusti a tačke rasporede
  (zajedno), tek onda se ime i sati lagano pojave. Natpisi su sitni (ime 1.3vh, sati 1.15vh).
  Zatamnjenje dna ekrana se tada skloni, da ne prekriva tačke.
  Tačka zajedno sa imenom i satima je jedna celina koja se ne preklapa sa drugima: tačke
  čija bi se imena sudarila se razmaknu (ili ime pređe na drugu stranu) i kliznu tu
  zajedno sa spuštanjem reda. Dok se istražuje, sporo plutanje tačaka miruje.
- Magla koja prati kursor: možda kasnije, Vuk razmišlja.
- Doba dana (noću dublje plavo, uveče toplije): ideja za kasnije.
- Brojevi u pozadini (broj igara, sati): odbijeno.

## Grafika

- Pozadina: Steam `library_hero_2x.jpg` (3840x1240) sa Steam servera, iste verzije
  kao lokalna slika, skine se jednom i čuva na disku. Ako ne može, koristi se
  lokalna slika iz Steam keša.
- Omoti i logo iz lokalnog Steam keša. Ako je korisnik u Steamu postavio svoj omot, pozadinu
  ili logo (Set custom artwork, `userdata/<nalog>/config/grid`), koristi se njegov.
- Pozadina je samo glavna slika (hero). Smenjivanje više slika je uklonjeno jer su
  slike sa prodavnice nasumične. Ako se ikad vrati, prelaz je samo lagani fade
  (korisnik je AFK), ne animacija kao pri skrolovanju.
- AI upscale (Real-ESRGAN) je opcija za kasnije, ako 2x pozadine ne budu dovoljno oštre na 4K.

## Animacije

Sve animacije koriste iste šablone, definisane na jednom mestu
(`ui/src/lib/motion.ts`). Nema odskakanja (bounce) ni preterivanja.

| Šablon    | Trajanje | Kriva                 | Za šta                                      |
| --------- | -------- | --------------------- | ------------------------------------------- |
| Scena     | 650 ms   | brz početak, nežan kraj | Zamena pozadine                           |
| Spuštanje | 1400 ms  | lagan početak, lagan kraj | Red se spušta kad se ide gore u istraživanje i kad nestane; nazad dolazi šablonom Scena |
| Ekran     | 320 ms   | brz početak, nežan kraj | Ulazak u ekran i izlazak (Library, Settings...); ekran koji odlazi nestaje za pola tog vremena, da ne ostane kao duh preko novog |
| Fokus     | 700 ms   | brz početak, nežan kraj | Svemir iza drugog ekrana izađe iz fokusa ili se izoštri; planete nestanu iza podešavanja |
| Strana igre | 420 ms | kreće odmah, mekano se smiri | Omot raste iz reda na stranu i pozadina se zatamni; ostali omoti odu za 280 ms, a logo, Play, brojke i dugmad dođu od 140. ms, svako 40 ms za prethodnim. Nazad isto unazad, za petinu brže |
| Drugi nivo | 480 ms | kreće odmah, mekano se smiri | Pozadina strane igre se zamagli, omot ode u ugao, redovi se podignu; nazad za petinu brže |
| Izoštravanje | 450 ms, pa 700 ms | mekan početak i kraj | Sa screenshota na screenshot: boje se pretope za 450 ms, a nova slika se izoštri za 700 ms |
| List uputstva | oko 1 s | kreće odmah, mekano legne | Okretanje lista uputstva; sledeći može da krene pre nego što prethodni legne |
| Površina  | 650 ms   | brz početak, nežan kraj | Tastatura i pretraga dolaze preko ekrana, malo odozdo; odu za 320 ms, lagan početak i kraj |
| Element   | 280 ms   | brz početak, nežan kraj | Izbor igre, skrol reda, naslov            |
| Klizanje  | 450 ms   | odlučan početak, mekano sletanje (quart) | Pomeranje igre u redu i susedi koji se sklanjaju |
| Pritisak  | 380 ms   | odlučan početak, mekano vraćanje | Dodavanje i uklanjanje igre |
| Svetlucanje | 4 s    | blag početak i kraj   | Svetlucanje tačaka igara (svaka 0,7x do 1,6x) |
| Ikonica   | 1000 ms  | lagan početak, lagan kraj | Ikonica izabrane kocke ili pločice pokaže čemu služi; kad kursor ode, vrati se za 900 ms, odmah i meko |
| Mikro     | 160 ms   | brz početak, nežan kraj | Svetlo na izabranom, zatamnjenje          |
| Paljenje  | 1800 ms  | blag početak i kraj   | Paljenje tačke nove igre |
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
- Izabrana igra se blago uveća (bez odskoka) i stoji u svetlu. Preko kartica ne prelazi nikakav odsjaj, ni preko velikih ni preko malih (Vuk, 2026-12-27).
- Naslov izabrane igre ulazi odozdo.
- Prelaz između početnog ekrana i drugih ekrana: ekran koji odlazi nestaje uz blago
  smanjenje, ekran koji dolazi se pojavljuje iz blagog uvećanja.
- Animacije moraju biti glatke i na 60 Hz: animiraju se samo pomeranje, veličina i
  providnost (rade na grafičkoj), a nova pozadina se prvo potpuno učita pa tek
  onda kreće prelaz.
- **Da sve bude lagano** (Vuk, 2026-12-15: "sve maksimalno lagano i optimizovano, to je vrlo bitno"):
  pravila su u odeljku **Pravila optimizacije**.
- **Svemir kao sunčev sistem** (Vuk, 2026-12-10): najigranija igra je sunce u centru; igre sa
  stotinama sati su planete, svaka na svojoj orbiti (orbite zbijene, planete raspoređene zlatnim
  uglom i kruže zajedno da se nikad ne sudare); igre sa desetinama sati su njihovi meseci, a
  igre sa 3 h i više mali meseci tih meseci (dublje ne ide). Razdaljine nisu realne, sve staje na ekran.
  Na Home je sistem malo bliže nego što bi tačno stao (1,35x; Vuk, 2026-12-24: „previše odzumiran"): spoljne planete na orbiti mogu da zađu iza
  reda igara ili uz ivicu. Istraživanje počinje od istog pogleda.
- **Ime i sati uz planete su veći** (Vuk, 2026-12-22): ime 2vh, sati 1.7vh (bili su 1.5 i 1.25, najsitniji tekst u avalonu). Sav ostali
  tekst je isti. Pošto veće ime traži više mesta, prvo ga dobijaju sunce i planete, pa tek onda meseci,
  a ime može da stane i ukoso od planete (na sva četiri ugla), ne samo sa strane, ispod i iznad.
- **Lutajuće planete** (Vuk, 2026-12-10): igre igrane manje od 3 h nemaju orbitu nego lutaju:
  svaka ide pravo svojim pravcem i svojim tempom (preko ekrana za oko 2,5 min), ali nikad ne
  ulazi u sunčev sistem: lutaju oko njega i sa strane, nežno ga zaobilaze, kao i jedna drugu
  (Vuk, 2026-12-10).
  Kad izađe sa jedne strane ekrana, izbledi i uđe sa druge.
  Svaka planeta se vrti oko svoje ose, a kad se scena okrene vidi se i druga strana.
  Brzina po pravilu kao kod pravih planeta: velike sporo, male brže (od jednog kruga za
  ~100 s do ~13 s), svaka malo brža ili sporija od onoga što joj veličina kaže, a poneka
  (oko 15%) se vrti na drugu stranu, kao Venera (Vuk, 2026-12-10).

## Pravila optimizacije

avalon treba da radi lako i na slabom računaru, za nekog ko igra samo stare igre (Vuk, 2026-12-16).
Važi za svaku novu stvar. Optimizacija nikad ne menja dogovoren izgled i ponašanje.

**Crtanje**
- Animiraju se samo pomeranje, veličina i providnost. Na elementu koji se pomera ne animira se ništa drugo, ni boja
  okvira: jedna boja koja se menja skine celu animaciju sa grafičke. Zato svetlo na izabranom dolazi providnošću, a dok ga nema (`visibility`) ne crta se.
- Što se ne vidi, ne crta se: tema iza slike igre ili pozadine shelfa je sakrivena, a iza drugog ekrana i menija miruje.
- **Bez Graphite-a** (`SkiaGraphite` je ugašen u `tauri.conf.json`, 2026-12-23): to je novi način crtanja u Edge-u, i u njemu
  slika u perspektivi (kutije na shelfovima) zadrži grafičku i do 50 ms. Izmereno na RX 6600 u 4K, brzo kroz PS2 i gore/dole
  kroz shelfove: sa 40 do 75 zakasnelih slika za 6 s na nulu, a memorija grafičke sa oko 1250 na 750 MB. Izgled je isti.
- Bez `backdrop-filter`: zamućuje se iz početka pri svakom pomeraju onoga što je ispred. Zamuti se jednom, unapred.
- **Broje se slojevi veličine ekrana.** U 4K je svaki od njih oko 2 do 4 % grafičke u svakom kadru dok se ispred bilo šta
  pomera, i kad sam miruje. Što stoji jedno preko drugog i kreće se zajedno, crta se kao jedna neprovidna slika:
  polje, svetla i noć teme su jedno platno (`lib/sky.ts`), a cela pozadina iza ekrana kad se smiri jedna slika (`lib/sheet.ts`). Zamućena slika se crta
  mala i raširi se: zato svemir iza ekrana sme da se vrti.
- **Bez `mask-image` preko sadržaja koji se skroluje na celom ekranu** (oko 12 % grafičke). Omoti nestaju pod traku iste
  te pozadine preko njih (`TopVeil.svelte`), što izgleda isto. Maska ostaje samo dok se i pozadina kreće i na malim listama.
- Sporo kretanje koje nikad ne staje (pan slike) ide kroz `drift` (`lib/drift.ts`), a svemir, svetla teme (`atBeats`) i pozadine
  shelfova iz addona prate isti takt: najviše 60 slika u sekundi, i na ekranu od 165 Hz. Svetla teme su tako spora da im je dosta 15.
  Nikad beskonačna CSS animacija preko celog ekrana.
- **Low (30 slika) važi za sve, a niko ne mora da misli na njega** (`lib/pace.ts`): trajanje i kriva se u CSS-u uvek pišu zajedno,
  `var(--motion-…) var(--ease-…)`, pa ih gradnja sama pretvori u korake; `Element.animate`, Svelte prelazi i
  `requestAnimationFrame` se usporavaju sami, a pritisak se odgovara na takt. Druge krive (`ease-in-out`) ne prate Low.
  Pozadina shelfa iz addona dobija takt porukom (`beat`, u `ADDONS.md`).
- Pozadina shelfa koja se ne vidi vraća grafičkoj memoriju svoje slike (`there`): slaba kartica ima samo 2 GB.
- Feed nosi masku samo dok mu redovi klize. Linija oko nečega što raste ide unutar ivice: spolja su za njom ostajale
  tanke bele linije.
- Nema prelaza koji traju minutima (`transition: 60s`): dok traju, ceo ekran se crta iz početka.
- Platno ili sloj veličine ekrana postoji samo dok na njemu ima nečega.
- Dugačke liste crtaju samo ono što je na ekranu i red-dva oko njega. Proba se i sa 700 igara.
- Promenljive u CSS-u se ne menjaju na redu igara pri svakom koraku (preračunao bi se ceo red).
- Ono što se prvi put crta, a grafička to dugo sprema (kutije, zamućenje svemira), spremi se dok se avalon pali (`Warmup.svelte`, `renderer.ts`).

**Mirovanje**
- Kad ništa ne diraš, ne radi ništa osim onog što se vidi da se kreće.
- **Dok se igra, avalonova stranica spava** (Vuk, 2026-12-22): 4 s pošto se sakrije ništa se u njoj ne izvršava, a memorija bez koje
  može ide igri (`src-tauri/src/sleep.rs`). Izmereno: avalon sa svim svojim procesima sa 677 na 475 MB, sama stranica sa 201 na 33 MB,
  a memorija koju drži za grafičku sa 434 na 205 MB. Po povratku je odmah tu, ista kakva je i ostavljena. Isto spava i overlay dok se ne pozove.
  - Na Macu to radi sam sistem (macOS 14 i noviji). Linux nema takvo spavanje: tamo se stranica skroz pusti, a po izlasku iz igre
    napravi ponovo, bez imena i pozdrava, pa pravo na Home posle kratkog čekanja.
  - Kad se avalon pokreće iz koda (`open.bat`, `npm run dev`), ništa ne spava (2026-12-23): uspavana stranica izgubi vezu sa
    Vite serverom i kad se probudi učita se iz početka, pa je avalon posle igre kretao od pozdrava na Home, a browser se
    otvarao prazan. Zato se memorija za vreme igre vraća samo u instaliranoj verziji.
  - Zato ništa u interfejsu ne sme da računa na to da radi dok je avalon iza igre: šta mora da se beleži tada, radi Rust.
- Kad je avalon iza igre ili sakriven (`stage.away`), staje sve: animacije, zvuk, preuzimanja. Po povratku
  se odmah pita iz početka. Svaki novi tajmer mora da poštuje to i da se ugasi kad njegov ekran ode.
- Sa prozorom se sakrije i njegova stranica (`front.rs`), inače pregledač i dalje radi dok igraš. Iza
  igre avalon sme da troši najviše oko 1 % jednog jezgra.
- Kontrolere čita jedna nit u Rustu (`pads.rs`): na 4 ms dok je avalon ispred, na 16 ms iza igre, na pola sekunde kad
  nijedan nije povezan. Telefon koji služi kao daljinski se ne čita, on se sam javi, pa dok miruje ne košta ništa. Stranica dobija samo promene, a sama gleda na 6 ms samo dok se nešto drži, i to tajmerom, ne sa
  svakim kadrom.
- Tišina ne troši procesor: zvuk koji se ne čuje se gasi, ne samo stišava.

**Podaci**
- Fajl se čita ponovo samo ako se promenio (`Kept` u `avalon-steam`); folder se izlista jednom, ne pita se za svaki fajl.
- Spiskovi igara su `$state.raw` i prolaze kroz `fresh` (`lib/fresh.ts`): što je isto ostaje isto, pa se ne crta ponovo.
- Spisak koji se crta sa `animate:flip` ne sme da zavisi od izabranog shelfa: Svelte bi pri svakom koraku merio svaku igru.
- Ništa u petlji po kadru ne sme da poredi svaku igru sa svakom.

**Provera**
- Prvo se izmeri, pa se popravlja, pa se opet izmeri. Popravka bez merljive razlike se ne zadržava.
- Mereno u 4K na 165 Hz (RX 6600), grafička (2026-12-21):
  - miruje: Settings i otvoren meni 0 %, Library i Media oko 6 % (svemir se vrti iza njih), igra na Home oko 8 %, svemir oko 10 %, stranica igre oko 12 %,
    shelf sa pozadinom iz addona 5 do 13 %;
  - brzo skrolovanje: Library gore/dole oko 14 %, levo/desno oko 7 %, Media oko 14 %, Settings oko 7 %, kursor i
    tastatura u Browseru oko 5 %, red igara na Home i feed oko 30 % (dve pozadine od 4K se pretapaju).
- Mereno u pravom avalonu, u 1080p na 60 Hz (RX 6600), grafička, High pa Low (2026-12-22):
  - miruje: Home 5 i 2,4 %, igra na Home 3,7 i 1,6 %, shelf sa PS2 pozadinom 6,6 i 2,9 %, Library 3,6 i 3,7 %;
  - brzo kretanje: gore/dole kroz shelfove 6 i 4,9 %, feed 11 i 9 %, Library gore/dole 7,8 i 6,8 %, ulaz i izlaz iz Library 12 i 8 %.
  Kartica tada radi usporeno, pa su brojevi veći nego što posao jeste. GT 1030 je oko 7 puta slabija: po proceni najviše
  oko 60 do 75 % na High u 1080p (feed u brzom kretanju). Na pravoj GT 1030 nije probano.
- Svetlo na izabranom (2026-12-26, 1080p na 165 Hz, RX 6600, proba): dok miruje ne košta ništa, a u brzom kretanju kroz igre i feed oko
  3 % grafičke više nego beli okvir (red igara sa oko 9 na oko 11 %, feed sa 15 na 17 %), bez ijedne preskočene slike. Pomeranje senke i brže gašenje nisu merljivo pomogli.
  Kad svetlo počne da se njiše (2026-12-28, 1080p na 60 Hz, RX 6600, proba): na Home i na igri nema merljive razlike, a u Settings, gde inače sve miruje, oko 1 %.
  Pokretanje igre u pozadini njene konzole (2026-12-29, RX 6600, proba): slika pozadine košta isto kao iza shelfa (svih devet, najviše 0,22 ms),
  a ceo ekran u 1080p na 60 Hz 4 do 7 % na High i oko 3,5 % na Low, koliko i shelf pre toga; u 4K najteža (prvi Xbox) oko 8 %.
  Ako nova stvar ovo primetno podigne, nije gotova.
