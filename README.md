# ArchPulse

Lokales Linux-Control-Center mit Tauri 2, React und Rust. GPL-3.0-or-later.

**Status: frühe, funktionsfähige Version 0.1.0; kein fertiggestelltes Vollprodukt gemäß dem ursprünglichen 47-teiligen Lastenheft.** Die Navigation bildet die Produktbereiche ab, der tatsächliche Funktionsumfang ist unten und in [FEATURE_MATRIX.md](docs/FEATURE_MATRIX.md) beschrieben. Nicht implementierte Aktionen werden nicht als hardwarebedingt unterstützt ausgegeben und nicht simuliert.

ArchPulse benötigt kein Konto, keine Cloud, keine Werbung und keine Telemetrie. Produktionsdaten kommen ausschließlich aus lokalen Linux-Schnittstellen. Nur ausdrücklich gestartete `checkupdates`-Prüfungen kontaktieren konfigurierte Repositories. Abhängigkeiten werden beim erstmaligen Build heruntergeladen.

![ArchPulse mit echten Messwerten, während der Entwicklung aufgenommen](docs/images/dashboard-futuristic.png)

## Tatsächlich implementiert

- Native Benutzer-GUI mit 22 Navigationsbereichen, globaler Funktions-/Prozesssuche, responsiver Sidebar, Tastaturfokus und Bestätigungsdialogen.
- Dunkles, helles, AMOLED-, Arch-, Cyberpunk- und System-Theme, Akzentfarbe, reduzierte Bewegung, Deutsch/Englisch/pt-BR.
- Ereignisbasiertes Live-Monitoring von CPU, RAM, Prozessen, Dateisystemkapazitäten, Netzwerkmengen und zugänglichen Sensoren. Maximal 60 Diagrammpunkte; längeres Intervall bei unsichtbarem Fenster.
- `/proc/meminfo`, MemAvailable, PSI, Swap und Memory Boost mit gezieltem, bestätigtem Schließen eigener Programme über pidfd. Keine Cache-Leerung und keine angeblichen RAM-Leistungsgewinne.
- Smart Scan mit echten abgeschlossenen Arbeitsschritten, Abbruchpunkten und strukturierten Ergebnissen: fehlgeschlagene Units, verwaiste Pakete, Journalgröße, Paketdatenbankprüfung, Netzwerk und Thumbnail-Cache.
- Exakter Thumbnail-Bereinigungsplan, manuelle Auswahl, Dry Run, Bestätigung, Revalidierung, Quarantäne und getrennte Schätzung/Messung des freien Platzes.
- Begrenzte Home-Verzeichnisanalyse, größte Dateien, Dateityp-Treemap, SHA-256-Duplikatgruppen; keine automatische Duplikatlöschung.
- XDG-Autostart-Analyse, benutzerbezogene Deaktivierungs-Overrides, persistente Originalsicherung und konfliktgeprüftes Undo.
- Feste, lesende Adapter für Pacman, Flatpak, systemd, systemd-analyze, checkupdates, Snapper-Konfigurationen, GameMode-Status und Energieprofile.
- Konfigurierbarer systemd-User-Timer für **ausschließlich lesende Diagnose**, auch ohne offene GUI.
- SQLite-Einstellungen, Verlauf, JSON-Export, strikter Konfigurationsimport, Historienaufbewahrung und eigene Verlaufslöschung.
- Separater D-Bus-Dienst für konservative `paccache`-Wartung, Polkit pro Aufruf, mindestens drei Paketversionen. Kein generischer Root-Datei- oder Befehlszugriff.
- Tray mit Öffnen/Beenden und normaler Fensterbedienung als Fallback.

## Voraussetzungen und Unterstützung

Arch, CachyOS und kompatible Arch-Derivate sind Zielsysteme. Tatsächlich lokal geprüft wurde nur die in [TESTING.md](docs/TESTING.md) angegebene CachyOS-Umgebung. COSMIC wurde mit XWayland und nativem Wayland geprüft. Kein Nachweis für KDE, GNOME, dedizierte AMD-/NVIDIA-GPUs oder Handhelds. Fehlende Sensoren und optionale Werkzeuge ergeben keine erfundenen Messwerte.

Benötigt: Linux x86_64, normaler Benutzer, grafische Sitzung, WebKitGTK 4.1, GTK 3, libappindicator, systemd/D-Bus für entsprechende Module. Entwicklung: Rust >=1.95, Node >=22.12, npm, C/C++-Werkzeuge, pkgconf und Linux-Entwicklungsbibliotheken. Aktuell aufgelöste Versionen stehen in Cargo.lock und package-lock.json. Die Tauri-3-Vorabversion wird bewusst nicht verwendet; Tauri 2.13 ist die gewählte stabile Hauptlinie.

Optionale Werkzeuge: pacman-contrib (`checkupdates`, `paccache`), Flatpak, Snapper, iproute2, power-profiles-daemon und GameMode. ArchPulse installiert nichts automatisch.

## Quellcode

Repository: https://github.com/immissmandy/archpulse

```sh
git clone https://github.com/immissmandy/archpulse.git
```

## Entwicklung und Start ohne Installation

```sh
cd archpulse
npm --prefix apps/desktop ci
npm --prefix apps/desktop run build
cargo build --locked -p archpulse -p archpulse-daemon --features tauri/custom-protocol
./target/debug/archpulse
```

Für Hot Reload:

```sh
cd apps/desktop
npm run tauri dev
```

Die GUI **nicht mit sudo** starten; Root wird abgewiesen. Ohne installierten Systemdienst bleiben Monitoring, Scans, benutzerbezogene Bereinigung und Autostart verfügbar. Eine Browser-Vorschau zeigt ausdrücklich keinen Systemzugriff und keine Beispielmesswerte.

## Produktionsbuild und Arch-Paket

```sh
npm --prefix apps/desktop run build
cargo build --release --locked -p archpulse -p archpulse-daemon --features tauri/custom-protocol -j 2
bash scripts/source-package.sh
cd packaging/arch
makepkg -s
sudo pacman -U ./archpulse-0.1.0-2-x86_64.pkg.tar.zst
archpulse
```

`makepkg -s` kann fehlende Build-Abhängigkeiten nach regulärer Pacman-Bestätigung installieren. Das wurde während der Entwicklung nicht auf dem Host ausgeführt. Die Installation aktiviert keine Wartung, führt keine Updates aus und verändert keine Leistungsprofile. Der privilegierte Dienst wird bei Bedarf über D-Bus aktiviert; keine pauschale Root-Freigabe. Für eigene CacheDir-Pfade außerhalb `/var/cache/pacman/pkg` muss ein Administrator das Service-Sandboxing gezielt prüfen und anpassen.

## Tests

```sh
bash scripts/check.sh
```

Die automatisierte Bereinigung verwendet private temporäre Fixture-Verzeichnisse. Native E2E-Prüfung: [TESTING.md](docs/TESTING.md). Es wurden keine Host-Caches, Host-Pakete oder Host-Dienste durch Wartungsaktionen verändert. Ergebnisse, bekannte Grenzen und nicht ausgeführte Prüfungen werden im Testbericht getrennt geführt.

## Sicherheitsmodell

Die Benutzer-GUI besitzt keine Shell- oder allgemeine Filesystem-API. IPC-Aufrufe haben feste Operationen. Die privilegierte D-Bus-API akzeptiert ausschließlich eine Aufbewahrungszahl 3–20; ihre Polkit-Subjektidentität stammt aus dem Bus-Header. Der Dienst bietet keine Root-Shell, beliebigen Pfade oder Paketdeinstallation an. Siehe [SECURITY_MODEL.md](docs/SECURITY_MODEL.md), [CLEANING_RULES.md](docs/CLEANING_RULES.md) und [SECURITY.md](SECURITY.md).

## Bekannte Einschränkungen

Das Lastenheft ist **nicht vollständig umgesetzt**. Insbesondere fehlen breite Anwendungs-/Browser-/AUR-/Gaming-Cleaner, Papierkorbverwaltung, Prioritätsänderungen, Dienständerungen, Profiländerungen, vollständige Paket-/AUR-Update-Transaktionen, Kerneländerungen, Snapshot-Erstellung/-Rollback, automatische Bereinigung und Desktop-Benachrichtigungen. Einige Verwaltungsbereiche liefern technische Quellausgaben statt vollständiger grafischer Verwaltungsabläufe. Es gibt keinen Gesamtzustands-Score ohne verlässliche vollständige Diagnoseabdeckung. Die Detailmatrix ist verbindlich für diese Version.

Die Anwendung ist noch nicht unabhängig sicherheitsauditiert. Gleiche Benutzeridentität und vertrauenswürdige eigene XDG-Verzeichnisse sind Teil der Sicherheitsannahmen. Performance-Ziele wie Start unter drei Sekunden gelten erst nach reproduzierbarer Messung als erreicht. Nicht vorhandene Funktionen sind keine abgeschlossenen Produktanforderungen.

## Fehlerbehebung

Fehlende Werkzeuge erscheinen als MissingDependency. Fehlendes D-Bus/systemd kann nur die entsprechenden Module blockieren. Einzelheiten unter [TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md). Ein Bereinigungsplan gilt fünf Minuten; danach erneut scannen. Bei zwischenzeitlich geänderten Dateien wird übersprungen statt blind gelöscht.

## Deinstallation

```sh
systemctl --user disable --now archpulse-diagnosis.timer
sudo pacman -R archpulse
```

Eigene Timerdateien und Anwendungsdaten bleiben bei Paketdeinstallation absichtlich erhalten. Bei Bedarf ausschließlich eigene `archpulse-diagnosis.{service,timer}` unter `$XDG_CONFIG_HOME/systemd/user/` entfernen und `systemctl --user daemon-reload` ausführen. Daten liegen unter `$XDG_DATA_HOME/archpulse` (Fallback `~/.local/share/archpulse`). Vor dem Löschen von Sicherungen Autostart-Overrides über ArchPulse wiederherstellen. Keine anderen Benutzerkonfigurationen entfernen.

## Dokumentation

[Architektur](docs/ARCHITECTURE.md) · [Entwicklung](docs/DEVELOPMENT.md) · [Testbericht](docs/TESTING.md) · [Funktionsmatrix](docs/FEATURE_MATRIX.md) · [Lizenzen](docs/THIRD_PARTY.md)
