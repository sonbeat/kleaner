<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português</b> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Software gratuito para liberar espaço no disco, para desenvolvedores, vibe coders e usuários comuns.</b><br>
  Código aberto, de uso gratuito.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=vers%C3%A3o%20mais%20recente&color=7c6dff" alt="Versão mais recente"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=downloads&color=34d399" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Baixar para Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Baixar para macOS</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Disco cheio, não consegue instalar outro projeto?

Cada projeto adiciona uma pasta `node_modules` de várias centenas de MB. Somam-se caches do npm e do pip, modelos de IA baixados, Docker, emuladores de celular... o disco vai enchendo em silêncio e ninguém avisa.

O Kleaner encontra e lista tudo isso. O lixo é removido, o que você ainda usa fica.

## O que limpa

- **Projetos antigos:** pastas `node_modules` e de build de projetos que você não usa mais
- **Caches de desenvolvimento:** npm, pip, uv, Gradle, Cargo... apagados e baixados de novo quando precisar
- **Modelos de IA:** HuggingFace, Ollama, arquivos de modelos de dezenas de GB que você não usa mais
- **Docker, Xcode, Simulator**
- **Lixo do sistema:** arquivos temporários, Lixeira, instaladores antigos, cache do navegador (o histórico e as senhas são mantidos)
- **Apps sem uso** e **arquivos duplicados** em Downloads

Também mostra quais pastas ocupam mais espaço em um disco e verifica a saúde do disco.

## Recursos

- **Limpeza rápida:** procura antecipadamente os grupos de lixo comuns. Por padrão, tudo vai para a Lixeira; você pode ativar **Excluir permanentemente**. Em Detalhes, pesquise arquivos e **deixe de fora** os que quer manter.
- **Limpeza profunda:** analisa o disco inteiro, sugere o que pode ser excluído, agrupado (builds, caches, modelos de IA, Docker, vídeos...).
- **Árvore de pastas:** navegue das pastas maiores para as menores e escolha o que excluir.
- **Arquivos grandes:** seus arquivos a partir de 100 MB, os maiores primeiro; você escolhe o que excluir. Sem arquivos do sistema e de apps.
- **Apps:** todos os apps, ordenados por tamanho. Os que não são usados há muito tempo ficam no topo, os demais embaixo. Descompactadores (Keka, The Unarchiver, WinRAR...) não aparecem na lista.
- **Saúde do disco:** estado de cada disco e espaço livre.
- **Configurações:** claro, escuro ou seguir o sistema; escala da interface 80–110%; 6 idiomas (Tiếng Việt, English, Deutsch, Français, Español, Português); verificar atualizações.

| Lixo em todo o disco | Arquivos grandes |
|---|---|
| <img src="docs/images/deep.png" alt="Limpeza profunda"> | <img src="docs/images/big.png" alt="Arquivos grandes"> |
| **Árvore de pastas** | **Saúde do disco** |
| <img src="docs/images/tree.png" alt="Árvore de pastas"> | <img src="docs/images/health.png" alt="Saúde do disco"> |

## É seguro?

- Só pré-seleciona lixo e o que pode ser baixado ou recompilado de novo. Vídeos, arquivos baixados... só aparecem para você decidir.
- Nunca mexe em arquivos do sistema. No Mac, as pastas do iCloud, Dropbox e Google Drive também são protegidas.
- Sempre mostra a lista e pede confirmação antes de excluir. Arquivos em uso são ignorados.
- Não precisa de rede nem de conta, e seus dados não são enviados para lugar nenhum.

## Instalação

Versão mais recente: **v3.0.4**

| Download | Plataforma | Tamanho |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, com instalador | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, sem instalar, executa direto | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel e Apple Silicon | 26 MB |

**Requisitos do sistema**

- Windows 10, 11
- macOS 11 ou mais recente, Intel e Apple Silicon

O Windows mostra **"O Windows protegeu o seu PC"**? Clique em **Mais informações → Executar assim mesmo**. O instalador ainda não tem certificado pago de assinatura de código, por isso o Windows avisa. Não é vírus.

O app avisa quando sai uma versão nova.

## Quão leve é

Medido no Windows 11, build de release, após uma análise profunda do disco C: (Limpeza profunda):

- **RAM:** cerca de 70 MB, não cresce com a quantidade de arquivos analisados.
- **Tamanho do arquivo:** `kleaner.exe` cerca de 34 MB, o instalador compactado fica com 13 MB.

Medido uma vez em uma única máquina. Ainda não testado em discos muito grandes nem no Mac.

## Stack

O Kleaner 3.0.4 é escrito inteiramente em Rust. Sem Electron, sem navegador embutido.

- **[Rust](https://www.rust-lang.org):** a linguagem principal, por isso RAM e CPU ficam baixas, e não há coletor de lixo rodando em segundo plano.
- **[Slint 1.19](https://slint.dev):** a interface. Desenhada com Skia na CPU (renderizador por software), sem GPU e sem navegador.
- **[rayon](https://crates.io/crates/rayon):** analisa pastas em paralelo entre os núcleos.
- **[sha2](https://crates.io/crates/sha2):** encontra arquivos duplicados por hash do conteúdo.
- **[trash](https://crates.io/crates/trash):** move itens para a Lixeira do sistema operacional.
- **windows-sys:** lê a tabela MFT do NTFS para varreduras rápidas do disco (precisa de permissão de administrador) e lê informações dos discos.
- **objc2 (macOS):** chama o Cocoa para a barra de título transparente, o visual de Mac.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Grátis

Grátis para todos, inclusive empresas. Se ajudar você, apoie pelo botão **Donate** dentro do app.

Para renomear, desenvolver e redistribuir, ou vender: fale com **sonbeat@kick.vn**. Detalhes na [licença](LICENSE.en.txt) (prevalece a [LICENSE](LICENSE) em vietnamita).

---

<sub>Para compilar você mesmo ou contribuir com regras de limpeza: veja [rust/README.md](rust/README.md).</sub>
