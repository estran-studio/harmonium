# R2 — Reprises de la batterie après la grosse caisse GM 35 (`gmd_country`, `gmd_afrocuban`)

**Statut** : branche `feat/021-reprises-batterie` (base `main` `0d52986`), `TUNING_VERSION` 46. Labo : branche locale `wquintal/021-r2-batterie` (rebasée sur le `main` du labo après R1, **non poussée** : les générateurs lisent
`references/styles/country-motifs.json` et `country_train_beat_straight.json` de cette branche). **Rien n'a été écouté** (aucun studio, aucun son) : William écoute avant la fusion (liens § 9). Méthode :
[`boucle-evaluation.md`](boucle-evaluation.md) (référence → L3 → L4 → règle des 0,05 → écoute).

## 1. Pourquoi une reprise

R1 (labo) a trouvé que la mesure de batterie ne lisait ni la **grosse caisse General MIDI 35** (seule la 36 était lue) ni le **tom 41** : Groove2Groove, Lakh et les archives jouent la 35 partout. Les références remesurées
changent la lecture de deux profils faits sur l'ancienne mesure :

| | ancienne mesure | remesure (R1) | conséquence |
|---|---|---|---|
| `train_beat` (P4) | « sans grosse caisse » (0 coup) | **2,87 coups par mesure**, vélocité 84,8 ; `C_VINCE` aux quatre temps (92,5 % des mesures, vélocité 87), `C_VINCE2` `x.......x.......` (92,3 %, vélocité 80) ; caisse claire et charleston inchangés | la prémisse de P4 est fausse : la grosse caisse revient |
| `contemporary`, `two_step`, `ballad`, `bluegrass` (N1) | 20 %, 16 %, 16 %, 7 % de mesures sans grosse caisse, jouées « au poids mesuré » | 0 %, 0 %, 1 %, 5 % | le motif « sans grosse caisse » n'existait pas : regénérer |
| `cha_cha`, `bolero`, `mambo`, `songo` (P1, P3) | kit sans grosse caisse ou presque (G2G mambo 0,00) | G2G mambo 1,36 par mesure ; 1,9–2,6 selon les sources | kit à remesurer |
| `son` (P2) | « le `son` de G2G n'a presque pas de kit » (`KIT_DELTA["son"] = -18`) | G2G 0,57 (65 % de mesures vides, inchangé) ; **LMD salsa 2,74, LMD clean 3,56, archives 1,21** | gardé tel quel, à réécouter (§ 10) |

## 2. Changements (un commit par étape)

1. **`gmd_country`, toutes les variantes** (`n1/generer.py` sur le `country-motifs.json` remesuré) : motifs de batterie regénérés, grosse caisse GM 35 ; le mode d'emploi du script note la remesure (`n1/mesures.json` : 147 patterns, 162 phrases).
2. **`gmd_country` / `train_beat`** : la grosse caisse du groupe « Train Beat » est remise (vélocité du rôle 80–87), caisse claire et charleston inchangés ; le contrat de test `…_sans_grosse_caisse` est réécrit en
   `le_train_beat_joue_la_caisse_claire_continue_aux_balais_sur_la_grosse_caisse_des_styles_train_beat` (fidèle à la référence : ≥ 90 % des mesures de caisse claire continue avec la grosse caisse en 1 et 3,
   2,0–3,9 coups par mesure, vélocité moyenne 70–100 pour la grosse caisse et 35–60 pour la caisse claire) ; le test du cadran Batterie (`le_cadran_batterie_de_l_hote…`, crans croissants) est gardé tel quel.
3. **`gmd_afrocuban`** (`p1/construire.py` sur les références remesurées) : kit de `cha_cha`, `bolero`, `mambo`, `songo` (probabilités par pas, grosse caisse GM 35, tom GM 41). **Le `son` ne bouge pas** (octet pour octet ; la percussion latine de P2 et les grilles de H2 non plus).
4. **Grosse caisse en motifs de mesure** (`construire.py`, densités 1 et 2) : voir § 3, c'est la pièce qui fait passer la règle. `construire.py` est devenu **idempotent** sur les marqueurs de H2 (`# p1:début harmonie …` : une seconde exécution
   dupliquait les marqueurs ; défaut antérieur à R2, corrigé sans toucher aux grilles).
5. `TUNING_VERSION` 46 (tuning.rs, README du cœur) ; READMEs des profils ; notes de correction dans `n1-country.md`, `p1-afrocubain.md`, `p2-percussions-latines.md`, `p3-mambo.md`, `p4-train-beat.md`.
6. Tests : `gmd_country_profile_tests.rs` (contrat du train beat, cadran), `gmd_afrocuban_sous_styles_tests.rs` (la grosse caisse du kit rejoue les motifs de mesure de la banque).

## 3. Première tentative refusée : la grosse caisse tirée pas par pas

Le kit de P1 tire chaque coup indépendamment à la probabilité mesurée du pas. Remesuré avec la grosse caisse, il **empire** la batterie de deux sous-styles (`make style-check`, 64 graines × 176 mesures, avant = `main`) :

| sous-style | batterie avant | batterie, kit « pas par pas » | delta | verdict |
|---|---:|---:|---:|---|
| `cha_cha` | 2,083 | 2,112 | +0,028 | passe |
| `bolero` | 2,015 | 2,075 | **+0,061** | **échoue** |
| `mambo` | 1,959 | 2,160 | **+0,201** | **échoue** |
| `songo` | 1,995 | 1,998 | +0,003 | passe |

Cause (mambo, métriques de la batterie, mesures de la première tentative) : des pas indépendants à 0,2–0,5 jouent des mesures de grosse caisse que **la banque ne contient pas** : couverture des motifs de grosse caisse 0,74 → 0,46, écart normalisé de la répétition du couple grosse
caisse / caisse claire 2,63 → 3,35 (valeurs de la référence : 0,53–0,68 sur les quatre retards). La référence a plus de grosse caisse (2,69 coups par mesure contre 0,94) mais la joue en mesures répétées, pas en pas isolés.

Correction (`construire.py`) : aux densités 1 et 2 la grosse caisse est jouée en **motifs de mesure de la banque** (`kick_patterns` des sources du kit, motif vide compris ; trois motifs au plus, part ≥ 5 %, un pattern par motif tiré au
poids mesuré) ; la densité 0 garde les seuils par pas. Le moteur refuse plus de 256 phrases de percussion (`MAX_PHRASES`) : les quatre sous-styles passent de quatre formes de phrase à deux (A puis B, en fin de partie ou non), le `son`
garde ses 72 (total 240). Motifs retenus :

| sous-style | motifs (part) |
|---|---|
| `cha_cha` | vide 48 %, `x.....x.x.....x.` 32 %, `x.....x.x.......` 20 % |
| `bolero` | `x.....x.x.......` 55 %, vide 32 %, `x.....x.x...x...` 12 % |
| `mambo` | vide 47 %, quatre temps 39 %, `......x.....x...` 14 % |
| `songo` | `...x..x....x..x.` 43 %, `x..x..x.x..x..x.` 37 %, `x.....x.x.....x.` 20 % |

## 4. Après : L3 (`make style-check PROFILE="gmd_country gmd_afrocuban" ALL_EXPOSED=1 L3_SEEDS=64 L3_BARS=176`)

**64 graines × 176 mesures** (176 = l'étendue retenue par G3 dans le `Makefile` du labo pour un profil à arc : 48 mesures ne couvrent que le premier chorus d'un arc de quatre ; ici onze chorus de 16 mesures, donc un air complet de ces profils),
grilles par défaut et utilisateur, **avant = `main` `0d52986` (TUNING 41) contre les références remesurées**, après = ce moteur (TUNING 46). Règle : une distance qui augmente de plus de 0,05 échoue. **Les deux profils PASSENT.**

### `gmd_country` — batterie

| sous-style | grille | avant | après | delta | verdict |
|---|---|---:|---:|---:|---|
| profil sans variante (réf. bluegrass) | défaut | 1,061 | 1,047 | −0,014 | passe |
| profil sans variante (réf. bluegrass) | utilisateur | 1,191 | 1,200 | +0,008 | passe |
| `ballad` | défaut | 0,793 | 0,723 | −0,070 | passe |
| `ballad` | utilisateur | 0,908 | 0,814 | −0,094 | passe |
| `bluegrass` | défaut | 0,903 | 0,883 | −0,020 | passe |
| `bluegrass` | utilisateur | 0,998 | 0,997 | −0,000 | passe |
| `contemporary` | défaut | 0,750 | 0,704 | −0,046 | passe |
| `contemporary` | utilisateur | 0,814 | 0,817 | +0,003 | passe |
| `train_beat` | défaut | 0,601 | 0,554 | −0,047 | passe |
| `train_beat` | utilisateur | 0,620 | 0,456 | −0,164 | passe |
| `two_step` | défaut | 1,138 | 1,104 | −0,034 | passe |
| `two_step` | utilisateur | 1,239 | 1,162 | −0,077 | passe |

### `gmd_afrocuban` — batterie

| sous-style | grille | avant | après | delta | verdict |
|---|---|---:|---:|---:|---|
| profil sans variante | défaut | 2,146 | 2,100 | −0,046 | passe |
| profil sans variante | utilisateur | 2,142 | 2,103 | −0,039 | passe |
| `bolero` | défaut | 2,015 | 1,958 | −0,056 | passe |
| `bolero` | utilisateur | 2,045 | 1,991 | −0,054 | passe |
| `cha_cha` | défaut | 2,083 | 2,006 | −0,077 | passe |
| `cha_cha` | utilisateur | 2,079 | 1,998 | −0,081 | passe |
| `mambo` | défaut | 1,959 | 1,656 | **−0,304** | passe |
| `mambo` | utilisateur | 1,954 | 1,656 | **−0,299** | passe |
| `son` | défaut | 2,501 | 2,501 | +0,000 | passe |
| `son` | utilisateur | 2,507 | 2,507 | +0,000 | passe |
| `songo` | défaut | 1,995 | 1,977 | −0,018 | passe |
| `songo` | utilisateur | 1,967 | 1,949 | −0,018 | passe |

**Lecture.** Sur 24 lignes de batterie, **19 baissent** (de −0,014 à −0,304), **2 sont inchangées par construction** (`son` : +0,000) et **3 ne baissent pas** : `contemporary` utilisateur +0,003, profil sans variante `country_bluegrass` utilisateur +0,008,
`bluegrass` utilisateur −0,000 : dans le bruit (le seuil de la règle est 0,05), mais le critère « plus proche de sa référence » n'est **pas strict** pour ces trois lignes. Basse, comping et harmonie : delta +0,000 sur les 53 lignes ; mise en place, tempo, swing :
−0,016 à +0,009 (les coups de grosse caisse bougent le micro-timing : `[INFERENCE]`, non isolé). Les batteries restent loin de leurs références pour l'afro-cubain (1,66–2,50) : le kit est un fond, la percussion latine (P2) porte le style ; seul le mambo fait un vrai pas.

### Batterie par métrique (grille par défaut, 64 × 176 ; référence = moyenne des sources)

| | métrique | avant | après | référence |
|---|---|---:|---:|---:|
| `train_beat` | grosse caisse, coups par mesure | 0,17 | **2,09** | 2,87 |
| | vélocité de la grosse caisse | 98,6 | **84,6** | 84,8 |
| | couples grosse caisse / caisse claire couverts | 0,02 | **0,62** | 0,96 |
| `contemporary` | grosse caisse, coups par mesure | 1,48 | 2,32 | 3,00 |
| `two_step` | grosse caisse, coups par mesure | 0,36 | 2,30 | 2,86 |
| `ballad` | grosse caisse, coups par mesure | 1,08 | 1,77 | 2,68 |
| `bluegrass` | grosse caisse, coups par mesure | 0,72 | 2,92 | 3,36 |
| `cha_cha` | grosse caisse, coups par mesure | 0,78 | 1,88 | 2,58 |
| | couverture des motifs de grosse caisse | 0,81 | 1,00 | 0,89 |
| `bolero` | grosse caisse, coups par mesure | 1,28 | 2,12 | 2,37 |
| `mambo` | grosse caisse, coups par mesure | 0,94 | 1,89 | 2,69 |
| | couples grosse caisse / caisse claire couverts | 0,48 | 0,46 | 0,63 |
| `songo` | grosse caisse, coups par mesure | 3,29 | 4,67 | 3,65 |
| | couverture des motifs de grosse caisse | 0,40 | 0,77 | 0,88 |

Reste (dit tel quel) : la grosse caisse du `songo` dépasse la référence (4,67 contre 3,65), la vélocité de la grosse caisse afro-cubaine est trop basse (48–60 contre 81–88 : vélocités du kit de P1, non retouchées), la couverture des motifs du mambo
(0,46 contre 0,76 en moyenne des deux sources) n'a pas bougé malgré les motifs de mesure (la source des archives est à 0,53 seulement).

## 5. Après : juge L4 (MAEST, 16 graines × 32 mesures)

| cible | P(cible) avant [IC90 de la base] | après | delta | verdict |
|---|---:|---:|---:|---|
| `gmd_country:train_beat` | 0,3 % [0,2 % ; 0,5 %] | 0,4 % | +0,08 pt | **passe** (juge : limite → limite) |
| `gmd_afrocuban:son` | 16,1 % [10,2 % ; 22,5 %] | 16,1 % | +0,00 pt | **passe** |
| `gmd_afrocuban:cha_cha` | 12,9 % [6,5 % ; 20,1 %] | 14,7 % | +1,78 pt | non concluant (le modèle ne reconnaît pas la référence : rang médian 66/400) |
| `gmd_afrocuban:bolero` | 0,6 % [0,2 % ; 1,2 %] | 0,5 % | −0,16 pt | non concluant (rang 174/400) |
| `gmd_afrocuban:mambo` | 0,1 % [0,06 % ; 0,2 %] | 0,2 % | +0,04 pt | non concluant (rang 100/400) |
| `gmd_afrocuban:songo` | 4,4 % [2,9 % ; 6,1 %] | 4,9 % | +0,52 pt | non concluant (AUC 0,56 < 0,65) |

Aucune ligne L4 ne baisse sous l'IC90 de la base ; les « non concluant » ne bloquent pas (règle du labo) mais ne prouvent rien non plus.

## 6. Règle d'acceptation

`make style-check PROFILE="gmd_country gmd_afrocuban" ALL_EXPOSED=1 ENGINE_DIR=<worktree> ENGINE_BIN=<binaire du worktree> PROFILES_DIR=<worktree>/profiles L3_SEEDS=64 L3_BARS=176` : **`gmd_country` PASSE, `gmd_afrocuban` PASSE**
(toutes les lignes L3 « passent », aucune « échoue » ; L4 : deux « passe », quatre « non concluant »). Le pass-through `L3_SEEDS` / `L3_BARS` de `make style-check` est repris de la branche G3 du labo (`5614467`, Makefile seul).

### Même règle à 16 graines × 48 mesures (le réglage par défaut du labo) — **bruit**

Même moteur, mêmes profils, mêmes références, 16 graines × 48 mesures (le défaut du Makefile du labo). **La règle ÉCHOUE sur trois lignes.** Batterie (24 lignes) : 19 baissent, 2 sont inchangées (`son`), 3 montent de +0,034 à +0,058 ;
je lis les trois échecs comme du bruit d'échantillon, pas comme une régression, parce que la même ligne à 64 × 176 est à ±0,015 :

| profil | sous-style | grille | couche | avant | après | delta | 64 × 176 (même ligne) |
|---|---|---|---|---:|---:|---:|---|
| `gmd_country` | profil sans variante | défaut | batterie | 1,172 | 1,230 | **+0,058** | 1,061 → 1,047 (−0,014) |
| `gmd_afrocuban` | profil sans variante | défaut | mise en place, tempo, swing | 0,847 | 0,951 | **+0,105** | 0,762 → 0,762 (+0,000) |
| `gmd_afrocuban` | `bolero` | utilisateur | mise en place, tempo, swing | 0,750 | 0,850 | **+0,100** | 0,753 → 0,754 (+0,001) |

Pourquoi du bruit (lecture, non démontrée) : 48 mesures ne couvrent que le premier chorus d'un arc de quatre (Makefile du labo, G3 : deux profils de même loi de tirage s'écartent de ±0,08 par couche à 16 graines) ; la ligne `country_bluegrass` est le profil
sans variante (un sous-style tiré par graine : 16 graines = quelques tirages par sous-style) ; pour les deux lignes de « mise en place, tempo, swing » (+0,10 à 16 × 48, ±0,001 à 64 × 176), **le mécanisme n'est pas isolé** : basse et comping sont à +0,000 sur les mêmes
graines, donc seule la batterie diffère, et c'est son micro-timing qui entre dans la mesure (`[INFERENCE]`). Batterie à 16 × 48, par sous-style (défaut / utilisateur) :

| sous-style | défaut avant → après (delta) | utilisateur avant → après (delta) |
|---|---|---|
| `ballad` | 0,988 → 0,894 (−0,094) | 0,912 → 0,815 (−0,097) |
| `bluegrass` | 1,072 → 1,113 (+0,041) | 0,984 → 0,979 (−0,005) |
| `contemporary` | 0,824 → 0,858 (+0,034) | 0,856 → 0,831 (−0,025) |
| `train_beat` | 0,605 → 0,376 (−0,229) | 0,599 → 0,438 (−0,160) |
| `two_step` | 1,306 → 1,287 (−0,019) | 1,238 → 1,159 (−0,079) |
| profil sans variante | 1,172 → 1,230 (+0,058) | 1,171 → 1,134 (−0,038) |
| afro-cubain, profil sans variante | 2,096 → 2,047 (−0,050) | 2,103 → 2,053 (−0,050) |
| `bolero` | 2,062 → 1,982 (−0,079) | 2,073 → 2,014 (−0,059) |
| `cha_cha` | 2,090 → 2,016 (−0,074) | 2,081 → 1,988 (−0,093) |
| `mambo` | 1,917 → 1,624 (−0,292) | 1,947 → 1,635 (−0,312) |
| `son` | 2,561 → 2,561 (+0,000) | 2,568 → 2,568 (+0,000) |
| `songo` | 1,977 → 1,959 (−0,018) | 1,971 → 1,953 (−0,018) |

Le L4 (16 × 32) est le même qu'au § 5 (clips en cache).

## 7. Acceptation du moteur

Journaux lus (pas seulement les codes de sortie) :

| commande | résultat |
|---|---|
| `cargo test --workspace -q --no-fail-fast` | 143 binaires de tests ; **un échec** : `harmonium-cli automation::tests::profile_d2_main_note_reference` (le golden `profile_d2_main.json` portait `TUNING_VERSION:41`) ; régénéré avec `HARMONIUM_UPDATE_GOLDENS=1` : **seule l'étiquette change** (`TUNING_VERSION:46`, les `runs` sont égaux champ à champ, vérifié par comparaison JSON) ; `cargo test -p harmonium-cli` rejoué : 34 + 4 tests, 0 échec |
| `cargo test -p harmonium --features odin` | 0 échec (34 binaires « ok ») |
| `cargo +stable test -p harmonium_bevy --no-default-features` et `… --features odin` | 13 tests, 0 échec (premier passage : doctests en erreur `E0463`, mon nettoyage du répertoire de build avait supprimé une bibliothèque compilée ; rejoué après reconstruction : vert) |
| `cargo check -p harmonium_studio` | vert |
| `make lint` (clippy du workspace, studio, `bevy/check` dont wasm32) | vert (avertissements `unwrap`/`panic` demandés par la cible : mêmes familles que `main`) |
| `cargo +nightly fmt --all -- --check` | vert (sortie vide) |
| `harmonium_determinism/scripts/run.sh` (wasm-bindgen 0.2.108) | natif = wasm : **201 / 201 fichiers identiques** |

Goldens : `harmonium_host/tests/golden_measures` et `main_golden_*` ne changent pas (aucun ne joue `gmd_country` ni `gmd_afrocuban`) ; le seul golden touché est l'étiquette de `profile_d2_main.json`. Aucun autre profil n'est touché (`git diff --stat` : `gmd_country`, `gmd_afrocuban`, READMEs).

## 8. Reproduire

- Labo (branche `wquintal/021-r2-batterie`, venv 3.12) : `make style-check PROFILE="gmd_country gmd_afrocuban" ALL_EXPOSED=1 ENGINE_DIR=<worktree> ENGINE_BIN=<worktree>/target/release/harmonium-cli PROFILES_DIR=<worktree>/profiles L3_SEEDS=64 L3_BARS=176`.
- Profils : `python3 specs/021-sous-styles/n1/generer.py --lab <labo R2>` puis `python3 specs/021-sous-styles/p1/construire.py --lab <labo R2>` (les deux sont idempotents ; `construire.py` ne touche pas aux grilles de H2).

## 9. Écoute de William (à ouvrir par William, en pause)

Liens `harmonium://open?profile=/Users/wq/Project/bascanada/harmonium_project/worktrees/feat-021-reprises-batterie/harmonium/profiles/<profil>&seed=<n>&variant=sous_style:<nom>` (graines de `n1-country.md` et `p3-mambo.md`).
À écouter : la **grosse caisse** (présente, vélocité 80–87 pour le `train_beat`, pas de « timekeeper sans pied »), son niveau contre la caisse claire aux balais ; le `train_beat` doit sonner moins « boîte à rythmes douce » qu'avant.

| profil | sous-style | graines | lien |
|---|---|---|---|
| `gmd_country` | `train_beat` | 17, 18, 22 | `harmonium://open?profile=…/profiles/gmd_country&seed=17&variant=sous_style:train_beat` |
| `gmd_country` | `contemporary` | 4, 5, 8 | `harmonium://open?profile=…/profiles/gmd_country&seed=4&variant=sous_style:contemporary` |
| `gmd_country` | `two_step` | 17, 18 | `harmonium://open?profile=…/profiles/gmd_country&seed=17&variant=sous_style:two_step` |
| `gmd_country` | `ballad`, `bluegrass` | 17 | `…&seed=17&variant=sous_style:ballad` / `…:bluegrass` |
| `gmd_afrocuban` | `mambo` | 13, 19, 20 | `harmonium://open?profile=…/profiles/gmd_afrocuban&seed=13&variant=sous_style:mambo` |
| `gmd_afrocuban` | `cha_cha` | 8, 16 | `…/gmd_afrocuban&seed=8&variant=sous_style:cha_cha` |
| `gmd_afrocuban` | `bolero` | 9, 37 | `…/gmd_afrocuban&seed=9&variant=sous_style:bolero` |
| `gmd_afrocuban` | `songo` | 1, 7, 17 | `…/gmd_afrocuban&seed=1&variant=sous_style:songo` |
| `gmd_afrocuban` | `son` (inchangé : témoin) | 2, 4, 6 | `…/gmd_afrocuban&seed=4&variant=sous_style:son` |

Le `son` : écouter si son kit à `KIT_DELTA −18` est trop discret au vu des sources autres que Groove2Groove (§ 10).

## 10. Limites et décisions sans William

- **`son` gardé tel quel** (consigne) : l'argument de P2 (« G2G n'a presque pas de kit ») tient pour Groove2Groove (0,57 coup par mesure) mais pas pour LMD salsa (2,74), LMD clean (3,56), archives (1,21) : **réécouter avant de garder −18**.
- Les trois lignes L3 à +0,000/+0,003/+0,008 (grille utilisateur) ne sont pas « plus proches » : bruit ; non corrigées (aucun réglage à la main pour passer la règle).
- Vélocité de la grosse caisse afro-cubaine trop basse (48–60 contre 81–88), grosse caisse du `songo` trop présente (4,67 contre 3,65) : réglages de kit de P1 que R2 ne retouche pas.
- Le moteur borne à 256 phrases de percussion : les sous-styles afro-cubains n'ont plus que deux formes de phrase (A puis B) ; relever `MAX_PHRASES` change le contrat de déterminisme, hors périmètre.
- Les mesures sans grosse caisse du labo étaient un défaut de mesure ; les profils d'autres styles (rock, funk, etc.) faits sur la même mesure ne sont pas repris ici (R1 a classé les écarts ; chaque reprise est une tâche à part).
- Labo non poussé : les données regénérées (`country-motifs.json`) vivent sur `wquintal/021-r2-batterie`.
