<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Software gratuito para liberar espacio en el disco, para desarrolladores, vibe coders y usuarios comunes.</b><br>
  Código abierto, de uso gratuito.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=%C3%BAltima%20versi%C3%B3n&color=7c6dff" alt="Última versión"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=descargas&color=34d399" alt="Descargas"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Descargar para Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Descargar para macOS</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## ¿Disco lleno, no puedes instalar otro proyecto?

Cada proyecto agrega una carpeta `node_modules` de varios cientos de MB. Suma cachés de npm y pip, modelos de IA que descargaste, Docker, emuladores de teléfono... el disco se llena poco a poco y nadie te avisa.

Kleaner encuentra y lista todo eso. Lo basura se borra, lo que todavía usas se queda.

## Qué limpia

- **Proyectos viejos:** carpetas `node_modules` y de build de proyectos que ya no tocas
- **Cachés de desarrollo:** npm, pip, uv, Gradle, Cargo... se borran y, si hace falta, se vuelven a descargar
- **Modelos de IA:** HuggingFace, Ollama, archivos de modelos de decenas de GB que ya no usas
- **Docker, Xcode, Simulator**
- **Basura del sistema:** archivos temporales, Papelera, instaladores viejos, caché del navegador (el historial y las contraseñas se conservan)
- **Apps sin usar** y **archivos duplicados** en Descargas

También muestra qué carpetas ocupan más espacio en una unidad y revisa la salud del disco.

## Funciones

- **Limpieza rápida:** busca de antemano los grupos de basura habituales. Por defecto, todo va a la Papelera; puedes activar **Borrar definitivamente**. En Detalles puedes buscar archivos y **Excluir** los que quieras conservar.
- **Limpieza profunda:** analiza la unidad completa, sugiere qué se puede borrar, agrupado (builds, cachés, modelos de IA, Docker, vídeos...).
- **Árbol de carpetas:** navega desde las carpetas más grandes hacia abajo y elige qué borrar.
- **Archivos grandes:** tus archivos desde 100 MB, los más grandes primero; tú eliges qué borrar. Sin archivos del sistema ni de apps.
- **Apps:** todas las apps, ordenadas por tamaño. Las que llevan mucho sin usarse están arriba, las demás debajo. No se listan los descompresores (Keka, The Unarchiver, WinRAR...).
- **Salud del disco:** estado de cada unidad y espacio libre.
- **Ajustes:** claro, oscuro o según el sistema; escala de la interfaz 80–110 %; 6 idiomas (Tiếng Việt, English, Deutsch, Français, Español, Português); buscar actualizaciones.

| Basura en toda la unidad | Archivos grandes |
|---|---|
| <img src="docs/images/deep.png" alt="Limpieza profunda"> | <img src="docs/images/big.png" alt="Archivos grandes"> |
| **Árbol de carpetas** | **Salud del disco** |
| <img src="docs/images/tree.png" alt="Árbol de carpetas"> | <img src="docs/images/health.png" alt="Salud del disco"> |

## ¿Es seguro?

- Solo preselecciona basura y lo que se puede volver a descargar o recompilar. Los vídeos, los archivos descargados... solo se muestran para que decidas tú.
- Nunca toca archivos del sistema. En Mac, las carpetas de iCloud, Dropbox y Google Drive también están protegidas.
- Siempre muestra la lista y vuelve a preguntar antes de borrar. Los archivos en uso se omiten.
- No necesita red ni cuenta, y tus datos no se envían a ningún sitio.

## Instalación

Última versión: **v3.0.4**

| Descarga | Plataforma | Tamaño |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, con instalador | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, sin instalar, se ejecuta directamente | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel y Apple Silicon | 26 MB |

**Requisitos del sistema**

- Windows 10, 11
- macOS 11 o posterior, Intel y Apple Silicon

¿Windows muestra **"Windows protegió tu PC"**? Haz clic en **Más información → Ejecutar de todas formas**. El instalador aún no tiene un certificado de firma de código de pago, por eso Windows avisa. No es un virus.

La app te avisa cuando hay una versión nueva.

## Qué tan ligera es

Medida en Windows 11, build de release, después de un análisis profundo de la unidad C: (Limpieza profunda):

- **RAM:** unos 70 MB, no crece con la cantidad de archivos analizados.
- **Tamaño del archivo:** `kleaner.exe` unos 34 MB, el instalador comprimido ocupa 13 MB.

Medido una vez en una sola máquina. Todavía no probado en unidades muy grandes ni en Mac.

## Stack

Kleaner 3.0.4 está escrito completamente en Rust. Sin Electron, sin navegador incluido.

- **[Rust](https://www.rust-lang.org):** el lenguaje principal, por eso la RAM y la CPU se mantienen bajas, y no hay recolector de basura ejecutándose en segundo plano.
- **[Slint 1.19](https://slint.dev):** la interfaz. Se dibuja con Skia en la CPU (renderizador por software), sin GPU y sin navegador.
- **[rayon](https://crates.io/crates/rayon):** analiza carpetas en paralelo entre núcleos.
- **[sha2](https://crates.io/crates/sha2):** encuentra archivos duplicados calculando hash del contenido.
- **[trash](https://crates.io/crates/trash):** mueve elementos a la Papelera del sistema operativo.
- **windows-sys:** lee la tabla MFT de NTFS para escaneos rápidos de la unidad (requiere permisos de administrador) y lee la información de las unidades.
- **objc2 (macOS):** llama a Cocoa para la barra de título transparente, el aspecto de Mac.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Gratis

Gratis para todos, incluidas las empresas. Si te resulta útil, apóyalo con el botón **Donate** dentro de la app.

Para renombrarlo, desarrollarlo y redistribuirlo, o venderlo: contacta a **sonbeat@kick.vn**. Detalles en la [licencia](LICENSE.en.txt) (prevalece la [LICENSE](LICENSE) en vietnamita).

---

<sub>Para compilarlo tú mismo o aportar reglas de limpieza: mira [rust/README.md](rust/README.md).</sub>
