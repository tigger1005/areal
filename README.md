## 🚁 Advanced Drone Terrain Mapper v1.0

Dieses Rust-Programm simuliert eine intelligente Drohnensteuerung für die systematische Vermessung von Terrain. 

### Features

- **Multi-Drohnen-Koordination**: 1-2 Drohnen arbeiten parallel und kollisionsfrei
- **Realistische Operationen**: 
  - Start: 4 Sekunden
  - Landen: 4 Sekunden  
  - Fliegen: 1 Sekunde
  - Höhenmessung: 0.5 Sekunden
- **Intelligente Pfadplanung**: Zickzack-Muster für vollständige Gebietsabdeckung
- **Kollisionsvermeidung**: Drohnen vermeiden Konflikte durch räumliche Trennung
- **Batteriemanagemement**: Realistischer Energieverbrauch mit Aufladewarnung
- **Terrain-Simulation**: Höhenprofile basierend auf mathematischen Funktionen
- **Echtzeit-Monitoring**: Live-Status und Fortschrittsanzeige

### Architektur

- `drone.rs` - Drohnenfunktionalität mit Zustandsmaschine
- `map.rs` - Terrain-Karte und Messdatenverwaltung  
- `controller.rs` - Hauptsteuerung mit Pfadplanung und Koordination
- `main.rs` - Benutzerinterface und Hauptschleife

### Verwendung

```bash
cargo run
```

Das Programm fragt nach der Anzahl Drohnen (1-2) und startet dann automatisch die Vermessung.

### Ausgabe

- Echtzeit-Karte mit Legende (. = ungemessen, X = Hindernis, M = in Messung, O = gemessen)
- Live-Status aller Drohnen (Position, Zustand, Batterie)
- Messfortschritt in Prozent
- Finale Höhenkarte und Statistiken

Das Programm demonstriert fortgeschrittene Konzepte wie Nebenläufigkeit, Zustandsmaschinen, Pfadplanung und realistische Drohnensimulation in Rust.