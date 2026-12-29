# sat-descarga-masiva

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

Client für Version 1.5 des Webservice des SAT, der mexikanischen Steuerbehörde,
zum Massen-Download von Rechnungen (CFDI) und Quellensteuerbescheinigungen.

Die API und ihre Dokumentation sind auf Spanisch, wie der Service selbst.

## Verwendung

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

Das Beispiel [`descargar`](../examples/descargar.rs) durchläuft den gesamten
Prozess, einschließlich des Wartens.

## Was es bietet

- **Die vier Schritte des Service**: Authentifizierung, Antrag, Überprüfung und
  Download, für Rechnungen und für Quellensteuerbescheinigungen.
- **Alle Kriterien der Version 1.5**: ausgestellt, erhalten oder nach
  Steuer-Folio; XML oder Metadaten; Status, Typ, Complement und Gegenparteien.
- **Die Regeln des SAT, vor dem Senden geprüft**, damit kein Antrag verschwendet
  wird.
- **Signaturen mit der e.firma in reinem Rust**, ohne OpenSSL. Es liest die
  Dateien `.cer` und `.key` direkt und unterscheidet die e.firma vom digitalen
  Siegel.
- **Jeder HTTP-Client.** Ohne das Feature `cliente` baut das Crate nur die
  Requests und liest die Responses, und du sendest sie.

## Bevor du es verwendest

- **Ein Antrag dauert** von Minuten bis Stunden, manchmal Tage. Überprüfe ihn
  alle paar Minuten.
- **Bewahre den Bezeichner jedes Antrags auf.** Der SAT lehnt einen Antrag ab,
  der mit einem laufenden identisch ist, und erlaubt nur zwei XML-Anträge mit
  denselben Kriterien.
- **Speichere die Pakete, sobald du sie bekommst.** Sie verfallen nach 72
  Stunden, und jedes kann zweimal heruntergeladen werden.
- **Geh sorgsam mit der e.firma um.** Sie ist deiner handschriftlichen
  Unterschrift gleichwertig. Committe sie nicht in ein Repository und gib sie
  nicht weiter.

## Wie es getestet wird

Der SAT hat keine Testumgebung, daher verwenden die automatisierten Tests eine
fiktive e.firma und einen lokalen Server, der seine Antworten nachahmt. Die
Signaturen werden mit dem öffentlichen Schlüssel verifiziert, und ihre
kanonische Form wurde mit `xmllint` geprüft. Die Nachrichten haben dieselbe
Struktur wie die von
[phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva),
der Referenz der Community.

Version 1.0.0 wurde nicht gegen den Live-Service getestet. Wenn dort etwas
fehlschlägt, eröffne ein Issue, ohne deine e.firma oder die gesendete Nachricht.

## Features

| Feature | Ergänzt |
|---|---|
| `cliente` | `Cliente`, das die Requests mit [`reqwest`](https://crates.io/crates/reqwest) sendet |

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions)
für Fragen.

## Lizenz

[sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva)
wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Dieses Projekt steht in keiner Verbindung zum Servicio de Administración
Tributaria.
