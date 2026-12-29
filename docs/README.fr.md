# sat-descarga-masiva

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

Client pour la version 1.5 du service web du SAT, l'administration fiscale
mexicaine, permettant de télécharger en masse des factures (CFDI) et des
certificats de retenue.

L'API et sa documentation sont en espagnol, comme le service lui-même.

## Utilisation

```sh
cargo add sat-descarga-masiva --features cliente
```

```rust,no_run
use sat_descarga_masiva::{Cliente, Consulta, Fiel, Servicio};
use std::fs;

async fn download() -> Result<(), Box<dyn std::error::Error>> {
    let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "password")?;
    let mut client = Cliente::new(Servicio::cfdi(), fiel)?;

    let (start, end) = ("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?);
    let id = client.solicitar(&Consulta::recibidos(start, end)).await?;

    // Minutes or hours later:
    let progress = client.verificar(&id).await?;
    for package in progress.paquetes() {
        fs::write(format!("{package}.zip"), client.descargar(package).await?)?;
    }
    Ok(())
}
```

L'exemple [`descargar`](../examples/descargar.rs) déroule l'ensemble du processus,
attente comprise.

## Ce qu'il propose

- **Les quatre étapes du service** : authentification, demande, vérification et
  téléchargement, pour les factures et pour les certificats de retenue.
- **Tous les critères de la version 1.5** : émis, reçus ou par folio fiscal ; XML
  ou métadonnées ; statut, type, complément et contreparties.
- **Les règles du SAT vérifiées avant l'envoi**, afin qu'aucune demande ne soit
  gaspillée.
- **Des signatures avec la e.firma en Rust pur**, sans OpenSSL. Il lit
  directement les fichiers `.cer` et `.key`, et distingue la e.firma du sceau
  numérique.
- **N'importe quel client HTTP.** Sans la fonctionnalité `cliente`, la crate se
  contente de construire les requêtes et de lire les réponses, et c'est vous qui
  les envoyez.

## Avant de l'utiliser

- **Une demande prend** de quelques minutes à plusieurs heures, et parfois des
  jours. Vérifiez-la à intervalles de plusieurs minutes.
- **Conservez l'identifiant de chaque demande.** Le SAT rejette une demande
  identique à une demande en cours, et n'autorise que deux demandes XML avec les
  mêmes critères.
- **Enregistrez les paquets dès que vous les obtenez.** Ils expirent au bout de
  72 heures, et chacun peut être téléchargé deux fois.
- **Prenez soin de la e.firma.** Elle équivaut à votre signature manuscrite. Ne
  la versionnez pas dans un dépôt et ne la partagez pas.

## Comment il est testé

Le SAT ne propose pas d'environnement de test ; les tests automatisés utilisent
donc une e.firma fictive et un serveur local qui imite ses réponses. Les
signatures sont vérifiées avec la clé publique, et leur forme canonique a été
contrôlée avec `xmllint`. Les messages ont la même structure que ceux de
[phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva),
la référence de la communauté.

La version 1.0.0 n'a pas été testée contre le service réel. Si quelque chose y
échoue, ouvrez une issue, sans y joindre votre e.firma ni le message qui a été
envoyé.

## Fonctionnalités

| Fonctionnalité | Ajoute |
|---|---|
| `cliente` | `Cliente`, qui envoie les requêtes avec [`reqwest`](https://crates.io/crates/reqwest) |

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions)
pour vos questions.

## Licence

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva) est
distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Ce projet n'est pas affilié au Servicio de Administración Tributaria.
