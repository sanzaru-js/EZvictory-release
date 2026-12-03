# Installer EZvictory (tutoriel en français)

Ce guide part d'un PC Windows sans aucun outil de développement et va jusqu'au
premier lancement du jeu. Comptez **environ 1 h** la première fois (téléchargements,
compilation, préparation des shaders).

> **Ce dépôt ne contient aucun fichier du jeu.** Il vous faut votre propre dump du
> jeu (le dossier qui contient `game_scarlett_master.exe`). Ce guide n'explique pas
> comment l'obtenir.

---

## 0. Vérifier le matériel

| | Minimum | Recommandé |
|---|---|---|
| Système | Windows 10 ou 11, 64 bits | Windows 11 |
| Processeur | x64 avec AVX2 | 8 cœurs / 16 threads (testé : Ryzen 7 7800X3D) |
| Carte graphique | Direct3D 12, shader model 6.6, mesh shaders | AMD Radeon RX 9070 XT 16 Go (la seule testée) |
| Mémoire vive | 32 Go | 64 Go |
| Disque | SSD NVMe pour le jeu | idem, + ~20 Go libres pour les caches |

- Le jeu réserve environ **30 Go de mémoire**. Avec 32 Go de RAM, laissez Windows gérer
  la taille du fichier d'échange (Paramètres → Système → Informations système →
  Paramètres avancés du système → Performances → Avancé → Mémoire virtuelle →
  « Gestion automatique ») et gardez au moins 40 Go libres sur ce disque.
- Cartes NVIDIA / Intel et anciennes AMD : peuvent fonctionner, **non testées**.
- Mettez à jour le pilote graphique avant de commencer.

## 1. Installer les outils

Trois logiciels, tous gratuits. Installez-les **dans cet ordre**.

### 1.1 Git

1. Téléchargez Git pour Windows : https://git-scm.com/download/win
2. Lancez l'installateur, laissez toutes les options par défaut.

### 1.2 Visual Studio Build Tools (compilateur C++ de Microsoft)

1. Téléchargez « Build Tools pour Visual Studio 2022 » :
   https://visualstudio.microsoft.com/fr/visual-cpp-build-tools/
2. Dans l'installateur, cochez la charge de travail
   **« Développement Desktop en C++ »** (elle inclut le SDK Windows). Rien d'autre.
3. Installez (plusieurs Go), puis **redémarrez le PC**.

### 1.3 Rust

1. Téléchargez `rustup-init.exe` : https://rustup.rs/
2. Lancez-le ; à la question, tapez `1` (installation par défaut) puis Entrée.
3. Fermez toutes les fenêtres PowerShell ouvertes (le `PATH` change).

La bonne version de Rust (fixée dans `rust-toolchain.toml`) sera téléchargée toute
seule à la première compilation.

### 1.4 Vérifier

Ouvrez une **nouvelle** fenêtre PowerShell (menu Démarrer → « PowerShell »,
**pas** en administrateur) et tapez :

```powershell
git --version
cargo --version
```

Chaque commande doit afficher un numéro de version. Si `cargo` est inconnu : fermez et
rouvrez PowerShell, sinon relancez `rustup-init.exe`.

## 2. Télécharger le code

Choisissez un dossier de travail **qui n'est pas** le dossier du jeu, par exemple
`C:\dev` :

```powershell
mkdir C:\dev
cd C:\dev
git clone https://github.com/sanzaru-js/EZvictory-release
cd EZvictory-release
```

## 3. Compiler

Toujours dans `C:\dev\EZvictory-release` :

```powershell
cargo build --locked --release -p victory
```

- Première fois : **5 à 15 minutes** (téléchargement de la bonne version de Rust et des
  dépendances, puis compilation). Les fois suivantes : 1 à 3 minutes.
- Succès = dernière ligne `Finished `release` profile ...`.
- Le résultat est `C:\dev\EZvictory-release\target\release\victory.exe`.

**Erreur `link.exe not found` ou `msvc` :** les Build Tools (étape 1.2) manquent ou la
charge « Développement Desktop en C++ » n'est pas cochée. Corrigez, redémarrez,
relancez la commande.

## 4. Installer l'exécutable à côté du jeu

1. Copiez `target\release\victory.exe` **dans le dossier du jeu**, à côté de
   `game_scarlett_master.exe`.
2. Renommez-le si vous voulez (par exemple `ezvictory.exe`) ; le nom n'a pas
   d'importance.

En PowerShell (remplacez `D:\Jeux\GTA6` par votre dossier) :

```powershell
copy C:\dev\EZvictory-release\target\release\victory.exe D:\Jeux\GTA6\ezvictory.exe
```

Rien d'autre à copier : les DLL FidelityFX d'AMD sont incluses dans l'exécutable.

## 5. Premier lancement : le launcher

Double-cliquez sur `ezvictory.exe` dans le dossier du jeu. **Ne le lancez pas en
administrateur** (le pilote garde alors son cache de shaders au mauvais endroit).

La fenêtre EZvictory s'ouvre avec 4 onglets : **HOME**, **GRAPHICS**, **PERFORMANCE**,
**GAME & TOOLS**. Survoler un réglage affiche son explication en bas.

### 5.1 Vérifier que le jeu est trouvé

Onglet **GAME & TOOLS** : le chemin du jeu doit être rempli. Sinon, cliquez **BROWSE**
et choisissez `game_scarlett_master.exe`.

### 5.2 Préparer les shaders (une seule fois)

Toujours dans **GAME & TOOLS** :

1. Cliquez **TRANSLATE**. Une fenêtre de progression s'ouvre : plusieurs minutes.
   Peut être arrêté et repris.
2. Puis cliquez **WARM USED**.
3. Optionnel : **WARM ALL** prépare tous les pipelines connus (environ **1 h** la
   première fois, reprend là où il s'est arrêté). Moins de saccades ensuite.

Laissez cochée **« Translate and warm before playing »** : avant chaque lancement, il
refait ce qui manque (rapide quand rien n'a changé).

À refaire : **TRANSLATE** quand une nouvelle version d'EZvictory le demande ; **WARM**
après chaque nouvelle compilation ou nouveau pilote graphique.

### 5.3 Réglages recommandés

Cliquez **RESTORE DEFAULTS** (onglet PERFORMANCE), puis vérifiez :

**GRAPHICS**

| Réglage | Valeur |
|---|---|
| Upscaler | FSR 4, Performance (écran 1080p) |
| Frame generation | On |
| Frame cap | 30 |
| Console | Series X |
| Ray-traced lighting | Off (coûte environ la moitié des fps) |

**PERFORMANCE**

| Réglage | Valeur |
|---|---|
| Fast renderer | On |
| Larger streaming limits | On |
| Software page table | On |
| Extra GPU optimizations | On |
| In-place memory | Windows + Buffers (2) |
| Worker threads | Auto |
| Write a log | On (utile pour signaler un problème) |

**SAFE SETTINGS** coupe toutes les optimisations récentes : c'est le premier essai si
le jeu plante ou s'affiche mal.

### 5.4 Jouer

1. Avant de jouer, **fermez** les navigateurs chargés, Discord (ou son accélération
   matérielle), les logiciels d'enregistrement : Windows donne sinon moins de mémoire
   vidéo au jeu.
2. Vérifiez qu'aucun ancien `victory.exe` / `ezvictory.exe` ne tourne encore
   (Gestionnaire des tâches).
3. Cliquez **PLAY** (ou Entrée).

Le launcher se cache pendant la partie et revient quand le jeu se ferme.
**La première partie après une compilation saccade** tant que le pilote prépare ses
pipelines : c'est normal, ça disparaît ensuite.

## 6. En jeu

| Touche | Effet |
|---|---|
| `F1` | Menu EZvictory (FSR, limite de fps, éclairage, cheats...) ; `F1` ou `Échap` ferme |
| `F5` | Noclip (vol libre), quand les cheats sont activés dans le menu `F1` |

Une **manette Xbox (XInput)** est recommandée. Le clavier et la souris marchent aussi ;
la correspondance des touches est décrite dans le [README](../README.md) (en anglais).

## 7. Mettre à jour

```powershell
cd C:\dev\EZvictory-release
git pull
cargo build --locked --release -p victory
copy target\release\victory.exe D:\Jeux\GTA6\ezvictory.exe
```

Puis, dans le launcher : **WARM USED** (et **TRANSLATE** si la version le demande).

## 8. En cas de problème

| Symptôme | À faire |
|---|---|
| Le launcher dit « Cache empty » / « REBUILD CACHE » | **TRANSLATE** puis **WARM USED** |
| Saccades la première partie | Normal (pipelines du pilote) ; **WARM ALL** les réduit |
| Plantage au lancement ou image cassée | **SAFE SETTINGS**, puis PLAY |
| « Out of memory » / gel avec le disque à 100 % | Fermer les autres programmes, agrandir le fichier d'échange (étape 0), 64 Go conseillés |
| L'antivirus bloque l'exécutable | Ajouter une exclusion pour le dossier du jeu (l'exe compilé par vous-même n'est signé par personne) |
| Autre | Activer **Write a log**, rejouer, puis **OPEN LOGS FOLDER** (`%LOCALAPPDATA%\revictory\logs`) et joindre le dernier `play-*.log` au signalement |

Emplacements utiles :

| Quoi | Où |
|---|---|
| Réglages du launcher | `%LOCALAPPDATA%\revictory\launcher.txt` |
| Réglages du menu F1 | `%LOCALAPPDATA%\revictory\overlay.txt` |
| Logs | `%LOCALAPPDATA%\revictory\logs\` |
| Caches shaders / pipelines | `%LOCALAPPDATA%\revictory\cache\` |
| Sauvegardes du jeu | `%LOCALAPPDATA%\revictory\data\` |

(Le dossier s'appelle encore `revictory` : c'est le nom hérité de ReVIctory.)

Pour tout le reste (options avancées, fonctionnement interne) : [README.md](../README.md)
(en anglais).
