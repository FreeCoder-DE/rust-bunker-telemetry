# High-Tech Bunker Telemetry Monitor (Rust)

Ein sicherheitskritisches Überwachungs- und Telemetrie-System in **Rust**, das die Lebenserhaltungs-, Energie- und Schutzsysteme eines autarken High-Tech-Schutzbunkers in Echtzeit auswertet.

## Features
- **System-Überwachung (`struct` & `impl`):** Prüft Sauerstoffgehalt, Treibstoffreserven des Notfall-Generators, 2-Jahres-Langzeitvorräte, NBC-Luftfilter-Integrität und den EMP-Schutzschild.
- **Typsichere Alarm-Logik (`enum` & `match`):** Unterscheidet zuverlässig zwischen `Nominal`, `Warning` und `Critical` ohne unsichere Speicherzugriffe.
- **Autarkie-Simulation:** Simuliert den Verbrauch und Systemzustand über mehrere hundert Tage hinweg.

## Ausführen
Den Code direkt im [Rust Playground](https://rust-lang.org) einfügen oder lokal mit `rustc` kompilieren:

```bash
rustc bunker_telemetry_monitor.rs
./bunker_telemetry_monitor
```
