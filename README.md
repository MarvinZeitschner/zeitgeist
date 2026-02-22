# zeitgeist

`zeitgeist` ist ein lokaler CLI-Time-Tracker in Rust. Damit kannst du Arbeitszeit für verschiedene Tasks/Projekte erfassen – inklusive Start/Stop, Pausen (`suspend`/`resume`) und Auswertung pro Task.

Die Daten werden in einer SQLite-Datei gespeichert (standardmäßig lokal in deinem Benutzerprofil).

Dauerhaft installieren:

```bash
cargo install --path .
```

## Features

- Lokales Time-Tracking ohne Cloud
- Tasks anlegen und wiederverwenden
- Laufende Session starten und beenden
- Pausen während einer laufenden Session erfassen
- Übersicht aller Tasks mit Gesamtzeit
- Detailansicht eines einzelnen Tasks mit Intervallen

## Befehle

### `add-task <NAME>`

Legt einen Task explizit an.

```bash
cargo run -- add-task "Kundenprojekt A"
```

### `start <TASK>`

Startet das Tracking für einen Task.

Wichtig:

- Es kann immer nur **ein** Task gleichzeitig laufen.
- Falls der Task noch nicht existiert, wird er automatisch erstellt.

```bash
cargo run -- start "Kundenprojekt A"
```

### `end [-c|--comment <TEXT>]`

Beendet den aktuell laufenden Task. Optional mit Kommentar.

```bash
cargo run -- end --comment "Daily + Bugfix #142"
```

### `suspend`

Startet eine Pause für den aktuell laufenden Task.

```bash
cargo run -- suspend
```

### `resume`

Beendet eine laufende Pause.

```bash
cargo run -- resume
```

### `list [-t|--task <NAME>]`

- `list`: Zeigt alle Tasks mit Gesamtzeit.
- `list --task <NAME>`: Zeigt alle Intervalle eines Tasks inkl. Dauer/Kommentar.

```bash
cargo run -- list
cargo run -- list --task "Kundenprojekt A"
```

## Alltag: Beispiel-Workflow

Beispiel: Du arbeitest tagsüber an zwei Projekten (`Kundenprojekt A`, `Internes Tooling`).

### 1) Morgens starten

```bash
cargo run -- start "Kundenprojekt A"
```

### 2) Kaffeepause erfassen

```bash
cargo run -- suspend
# ... Pause ...
cargo run -- resume
```

### 3) Session mit Kontext beenden

```bash
cargo run -- end --comment "Konzept + Abstimmung mit Team"
```

### 4) Projekt wechseln

```bash
cargo run -- start "Internes Tooling"
# ... Arbeit ...
cargo run -- end --comment "Refactoring CLI-Formatter"
```

### 5) Tagesüberblick prüfen

```bash
cargo run -- list
cargo run -- list --task "Kundenprojekt A"
```

So bekommst du am Ende des Tages schnell eine nachvollziehbare Aufstellung deiner Zeiten pro Projekt und pro Arbeitsblock.

## Typische Regeln & Fehlerfälle

- `start` schlägt fehl, wenn bereits ein Task läuft.
- `end` schlägt fehl, wenn kein Task läuft.
- `suspend` funktioniert nur bei laufendem Task.
- `resume` funktioniert nur bei aktiver Pause.
- `add-task` schlägt fehl, wenn der Name bereits existiert.

Die Fehler werden als klare Meldung in der Konsole ausgegeben.

## Datenbank

Standardmäßig nutzt `zeitgeist` SQLite mit einem automatisch erzeugten Pfad:

- macOS typischerweise unter `~/Library/Application Support/com.zeitgeist.zeitgeist/zeitgeist.db`

Du kannst die DB per Umgebungsvariable überschreiben:

```bash
export DATABASE_URL="sqlite:///absoluter/pfad/zeitgeist.db?mode=rwc"
```

## Migrationen (Schema verwalten)

Falls du an der Entwicklung arbeitest und DB-Migrationen ausführen willst:

```bash
cargo run -p migration -- up
```

Weitere Migration-Kommandos findest du in [migration/README.md](migration/README.md).
