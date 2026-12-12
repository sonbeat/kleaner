<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Logiciel gratuit pour libérer de l'espace disque, pour les développeurs, les vibe coders et les utilisateurs courants.</b><br>
  Open source, utilisable gratuitement.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=derni%C3%A8re%20version&color=7c6dff" alt="Dernière version"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=t%C3%A9l%C3%A9chargements&color=34d399" alt="Téléchargements"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Télécharger pour Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Télécharger pour macOS</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Disque plein, impossible d'installer un autre projet ?

Chaque projet ajoute un dossier `node_modules` de plusieurs centaines de Mo. S'ajoutent les caches npm et pip, les modèles d'IA téléchargés, Docker, les émulateurs de téléphone... le disque se remplit discrètement et personne ne vous prévient.

Kleaner trouve et liste tout cela. Les déchets sont nettoyés, ce que vous utilisez encore est conservé.

## Ce qui est nettoyé

- **Anciens projets :** dossiers `node_modules` et de build des projets que vous ne touchez plus
- **Caches de développement :** npm, pip, uv, Gradle, Cargo... supprimés, et retéléchargés si besoin
- **Modèles d'IA :** HuggingFace, Ollama, fichiers de modèles de plusieurs dizaines de Go que vous n'utilisez plus
- **Docker, Xcode, Simulator**
- **Déchets système :** fichiers temporaires, Corbeille, anciens installeurs, cache du navigateur (historique et mots de passe conservés)
- **Applications inutilisées** et **fichiers en double** dans Téléchargements

Kleaner peut aussi montrer quels dossiers occupent le plus de place sur un disque, et vérifier la santé du disque.

## Fonctionnalités

- **Nettoyage rapide :** recherche à l'avance les groupes de déchets courants. Par défaut, tout part dans la Corbeille ; vous pouvez activer **Supprimer définitivement**. Dans Détails, cherchez un fichier et **Excluez** ceux à garder.
- **Nettoyage approfondi :** analyse tout le disque, suggère ce qui peut être supprimé, regroupé (builds, caches, modèles d'IA, Docker, vidéos...).
- **Arborescence :** parcourez les plus gros dossiers en descendant, choisissez ce qu'il faut supprimer.
- **Gros fichiers :** vos fichiers de plus de 100 Mo, les plus gros en premier ; vous choisissez quoi supprimer. Sans fichiers système ni d'applications.
- **Applications :** toutes les applications, triées par taille. Celles inutilisées depuis longtemps sont en haut, les autres en dessous. Les outils d'archivage (Keka, The Unarchiver, WinRAR...) ne sont pas listés.
- **Santé du disque :** état de chaque disque et espace libre.
- **Paramètres :** clair, sombre ou selon le système ; échelle de l'interface 80–110 % ; 6 langues (Tiếng Việt, English, Deutsch, Français, Español, Português) ; recherche de mises à jour.

| Déchets sur tout le disque | Gros fichiers |
|---|---|
| <img src="docs/images/deep.png" alt="Nettoyage approfondi"> | <img src="docs/images/big.png" alt="Gros fichiers"> |
| **Arborescence** | **Santé du disque** |
| <img src="docs/images/tree.png" alt="Arborescence"> | <img src="docs/images/health.png" alt="Santé du disque"> |

## Est-ce sûr ?

- Ne sont présélectionnés que les déchets et ce qui peut être téléchargé ou reconstruit à nouveau. Les vidéos, les fichiers téléchargés... sont seulement affichés, pour que vous décidiez.
- Les fichiers système ne sont jamais touchés. Sur Mac, les dossiers iCloud, Dropbox et Google Drive sont aussi protégés.
- La liste est toujours affichée et la confirmation redemandée avant toute suppression. Les fichiers ouverts sont ignorés.
- Aucun réseau ni compte nécessaire, et vos données ne sont envoyées nulle part.

## Installation

Dernière version : **v3.0.4**

| Téléchargement | Plateforme | Taille |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, avec programme d'installation | 13 Mo |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, sans installation, lancement direct | 34 Mo |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel et Apple Silicon | 26 Mo |

**Configuration requise**

- Windows 10, 11
- macOS 11 ou plus récent, Intel et Apple Silicon

Windows affiche **« Windows a protégé votre PC »** ? Cliquez sur **Informations complémentaires → Exécuter quand même**. Le programme d'installation n'a pas encore de certificat de signature de code payant, c'est pour cela que Windows avertit. Ce n'est pas un virus.

L'application vous prévient quand une nouvelle version sort.

## Sa légèreté

Mesurée sous Windows 11, build de release, après une analyse approfondie du disque C: (Nettoyage approfondi) :

- **RAM :** environ 70 Mo, ne grandit pas avec le nombre de fichiers analysés.
- **Taille du fichier :** `kleaner.exe` environ 34 Mo, le programme d'installation compressé fait 13 Mo.

Mesurée une seule fois sur une machine. Pas encore testée sur de très gros disques ni sur Mac.

## Stack

Kleaner 3.0.4 est entièrement écrit en Rust. Pas d'Electron, pas de navigateur intégré.

- **[Rust](https://www.rust-lang.org) :** le langage principal, donc RAM et CPU restent bas, et aucun ramasse-miettes ne tourne en arrière-plan.
- **[Slint 1.19](https://slint.dev) :** l'interface. Dessinée avec Skia sur le CPU (rendu logiciel), sans GPU ni navigateur.
- **[rayon](https://crates.io/crates/rayon) :** analyse les dossiers en parallèle sur plusieurs cœurs.
- **[sha2](https://crates.io/crates/sha2) :** trouve les fichiers en double par hachage du contenu.
- **[trash](https://crates.io/crates/trash) :** envoie les éléments dans la Corbeille du système.
- **windows-sys :** lit la table MFT de NTFS pour des analyses rapides de disque (nécessite les droits administrateur) et lit les informations des disques.
- **objc2 (macOS) :** appelle Cocoa pour la barre de titre transparente, l'aspect Mac.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Gratuit

Gratuit pour tout le monde, y compris les entreprises. Si cela vous aide, soutenez-le via le bouton **Donate** dans l'application.

Pour le renommer, le développer et le redistribuer, ou le vendre : contactez **sonbeat@kick.vn**. Détails dans la [licence](LICENSE.en.txt) (la [LICENSE](LICENSE) en vietnamien prévaut).

---

<sub>Pour le compiler vous-même ou proposer des règles de nettoyage : voir [rust/README.md](rust/README.md).</sub>
