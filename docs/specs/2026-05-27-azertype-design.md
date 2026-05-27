# Azertype — Design v1

> Date : 2026-05-27
> Statut : design validé, prêt pour plan d'implémentation.

## Vision

Application de bureau native pour s'entraîner à la frappe au **clavier AZERTY**, avec
des **textes français qui ont du sens** (phrases et paragraphes d'œuvres, pas des mots
aléatoires). L'utilisateur peut **visualiser** le texte, se le faire **dicter** (avec
réglage de vitesse), ou les deux. Publiable sur le store Fedora (Flathub).

Différenciateur vs les trainers existants sous Fedora : AZERTY natif, textes réels et
cohérents, dictée audio de qualité, 100 % hors-ligne.

## Décisions verrouillées

| Sujet | Choix |
|---|---|
| Forme | App de bureau native, publiable sur Flathub / store Fedora |
| Stack | **Rust + GTK4 + libadwaita** (look natif GNOME) |
| Build | **Meson + Cargo** (standard des apps GNOME publiées) |
| Réseau | Aucun — **100 % hors-ligne** |
| Textes | **Corpus intégré** (domaine public), classés par **thème + difficulté** |
| Dictée | **Piper** embarqué (voix FR neuronale), réglage de vitesse |
| Frappe | **Bloquante** : on n'avance qu'avec la bonne touche, faute surlignée en rouge |
| Modes | 2 réglages indépendants : *texte visible/masqué* + *dictée on/off* |
| Stats | Vitesse (MPM/CPM), précision (%), touches problématiques, historique/progression |
| Stockage | **SQLite** (`rusqlite`) dans le dossier XDG data |

## Périmètre

### Inclus v1
- Bibliothèque d'extraits du domaine public classés par thème et difficulté.
- Écran de frappe avec correction bloquante et surlignage temps réel.
- Dictée Piper avec slider de vitesse, play/pause.
- Réglages indépendants « texte visible/masqué » et « dictée on/off ».
- Écran de résultats : MPM, CPM, précision, top des touches fautives.
- Historique persistant + courbe de progression.
- Préférences (vitesse de dictée par défaut, mode par défaut, thème clair/sombre suit le système).

### Hors scope v1 (YAGNI)
- Import de textes perso (.txt/.epub).
- Récupération de textes en ligne.
- Autres dispositions clavier ou autres langues.
- **Clavier AZERTY visuel à l'écran** (surlignage de la prochaine touche / du doigt) → reporté en v2.

## Architecture

Cinq composants isolés, chacun avec une responsabilité unique et une interface claire.

```
┌─────────────────────────────────────────────┐
│                UI (GTK4 / libadwaita)        │
│  Accueil · Frappe · Résultats · Historique   │
│            · Préférences                     │
└───────┬───────────────┬──────────────┬───────┘
        │               │              │
        ▼               ▼              ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│ Moteur frappe│ │ Module dictée│ │  Stockage    │
│  (Rust pur)  │ │   (Piper)    │ │  (SQLite)    │
└──────────────┘ └──────────────┘ └──────────────┘
        ▲
        │ lit
┌──────────────┐
│   Corpus     │
│ (gresource)  │
└──────────────┘
```

### 1. Moteur de frappe (`engine`) — Rust pur, sans UI
Responsabilité : transformer une suite de frappes en état d'exercice et en statistiques.
- Entrée : le texte attendu + un flux d'évènements clavier (caractère saisi, backspace).
- Logique **bloquante** : un caractère erroné ne fait pas avancer le curseur ; il est
  marqué comme faute (compteur + position) puis attend la bonne touche.
- Sortie temps réel : position courante, état de chaque caractère (à venir / juste / faute courante).
- Calculs en fin (et live) : MPM, CPM, précision (%), nombre de fautes, **fautes par
  touche** (map `char → compte`).
- Aucune dépendance GTK : 100 % testable en isolation (TDD).

Interface indicative :
```rust
struct Engine { /* texte attendu, position, fautes, horloge */ }
impl Engine {
    fn new(target: &str) -> Self;
    fn input(&mut self, c: char) -> InputResult; // Correct | Wrong | Finished
    fn backspace(&mut self);
    fn stats(&self) -> Stats; // mpm, cpm, accuracy, errors, per_key_errors
    fn state(&self) -> &[CharState]; // pour le rendu UI
}
```

### 2. UI (GTK4 / libadwaita)
- `AdwApplicationWindow` + `AdwNavigationView` (ou `AdwViewStack`) pour naviguer entre écrans.
- **Accueil** : liste des thèmes (`AdwPreferencesGroup` / cartes), sélection difficulté,
  bouton « Commencer » (extrait choisi ou aléatoire).
- **Frappe** : zone de texte rendue depuis `Engine.state()` (caractères tapés en vert,
  faute courante en rouge, à venir en gris), masquable selon le réglage ; barre de
  dictée (play/pause + slider vitesse) visible si dictée activée ; capture clavier.
- **Résultats** : MPM, CPM, précision, liste des touches les plus fautives, bouton rejouer / retour.
- **Historique** : liste des sessions + courbe simple de progression (vitesse & précision dans le temps).
- **Préférences** : `AdwPreferencesWindow` (vitesse dictée par défaut, mode par défaut).
- Suit le thème clair/sombre du système (libadwaita).

### 3. Module dictée (`tts`) — Piper
- **Piper** lancé en **sous-processus** avec un **modèle de voix FR embarqué**
  (`fr_FR-*.onnx` + `.onnx.json`) et les données `espeak-ng-data` (phonémisation), le
  tout bundlé dans le Flatpak.
- Texte → Piper → audio (WAV/PCM) → lecture via **GStreamer** (`gstreamer-rs`, déjà
  présent dans `org.gnome.Platform`).
- **Vitesse** : slider mappé sur `--length-scale` de Piper (plus grand = plus lent).
- Contrôles : play / pause, (re)lecture de l'extrait courant.
- Interface isolée : `Tts::speak(text, speed) -> handle` avec stop/pause, indépendante de l'UI.

### 4. Corpus
- Extraits du **domaine public** uniquement (Wikisource / Project Gutenberg FR :
  Hugo, Maupassant, Verne, Flaubert, etc.).
- Embarqués via **gresource** ; chargés en mémoire au démarrage.
- Format : un fichier **JSON** structuré par thème (universel, facile à produire depuis
  Wikisource/Gutenberg), chaque extrait = `{ titre, auteur, source, difficulté, texte }`.
- Classement par **thème** (ex. roman, conte, poésie, presse d'époque) et **difficulté**
  (longueur, densité de ponctuation/accents).
- La **provenance** (auteur, œuvre, source) est conservée et affichable (crédit + preuve du domaine public).

### 5. Stockage (`store`) — SQLite via `rusqlite`
- Base unique dans `XDG_DATA_HOME/azertype/` (hors-ligne, par utilisateur).
- Schéma indicatif :
```sql
CREATE TABLE sessions (
  id INTEGER PRIMARY KEY,
  started_at TEXT NOT NULL,        -- ISO 8601
  extract_id TEXT NOT NULL,
  theme TEXT NOT NULL,
  difficulty TEXT NOT NULL,
  mpm REAL NOT NULL,
  cpm REAL NOT NULL,
  accuracy REAL NOT NULL,          -- 0..100
  errors INTEGER NOT NULL,
  mode TEXT NOT NULL               -- visible/masqué + dictée on/off
);
CREATE TABLE key_errors (
  session_id INTEGER NOT NULL REFERENCES sessions(id),
  key TEXT NOT NULL,               -- caractère fautif
  count INTEGER NOT NULL,
  PRIMARY KEY (session_id, key)
);
```
- Requêtes pour l'historique (séries temporelles MPM/précision) et l'agrégat global des touches problématiques.

## Modèle de modes

Les 3 modes demandés se ramènent à **deux réglages orthogonaux** :

| Texte | Dictée | = Mode |
|---|---|---|
| Visible | Off | Visualiser |
| Masqué | On | Vraie dictée |
| Visible | On | Les deux |

(Masqué + dictée Off est inutile et désactivé.) En mode masqué, le texte se révèle à la
correction / fin d'exercice.

## Flux d'un exercice

1. Accueil → choisir un **thème** + **difficulté**.
2. Choisir un extrait précis ou « au hasard ».
3. Écran de frappe : texte affiché ou masqué selon réglage ; dictée jouée si activée.
4. Frappe **bloquante**, surlignage temps réel (vert / rouge / gris).
5. Fin de l'extrait → **écran résultats** (MPM, CPM, précision, top touches fautives).
6. Session **enregistrée** → visible dans l'historique / la courbe de progression.

## Spécificités AZERTY (FR)

- Le moteur gère nativement accents (é è à ç ù ê î ô û ï…), ponctuation française
  (« » – …, espaces fines), et caractères en **AltGr** (@ # € etc.).
- Le suivi « touches problématiques » est particulièrement pertinent sur ces caractères :
  c'est un apport direct vs les trainers QWERTY.

## Packaging Flatpak

- Runtime : `org.gnome.Platform` / SDK (version récente), extension Rust SDK.
- Build : **Meson** orchestrant **Cargo** (gère gresource, `.desktop`, icône, métadonnées AppStream, install).
- Sources bundlées : binaire/lib Piper, modèle de voix FR, `espeak-ng-data`.
- **App ID** réseau-inversé, p.ex. `io.github.<pseudo>.Azertype` — à fixer selon le
  compte GitHub / domaine utilisé pour la soumission Flathub.
- Métadonnées AppStream (description, captures, licence) requises pour le store.

## Tests

- **TDD strict** sur le moteur de frappe : avancement bloquant, comptage des fautes,
  calcul MPM/CPM/précision, cas accents et AltGr, backspace.
- Tests d'intégration légers sur le stockage (insertion session, agrégats, séries historiques).
- Pas de tests UI obsessionnels — on vérifie les régressions importantes.

## Risques & points d'attention

- **Intégration Piper en Flatpak** : taille du bundle (voix ~20-60 Mo) et chemins des
  données `espeak-ng` à câbler correctement dans le sandbox. À prototyper tôt.
- **Latence dictée** : pré-générer l'audio par phrase pour un play réactif.
- **Constitution du corpus** : sélectionner et nettoyer les extraits (encodage,
  guillemets, sauts de ligne) ; vérifier le domaine public.
- **Premier projet Rust/GTK** : prévoir un squelette minimal (fenêtre + un écran) avant
  d'empiler les composants.
