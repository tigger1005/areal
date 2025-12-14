use crate::drone::{Drone, DroneState};
use crate::map::{Map, MeasurementPoint, TileType};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct DroneController {
    drones: Vec<Drone>,
    map: Map,
    measurements: Vec<MeasurementPoint>,
    path_planner: PathPlanner,
    assignments: HashMap<usize, (usize, usize)>, // drone_id -> (x, y)
    last_update: Instant,
    mission_start_time: Option<Instant>,
}

struct PathPlanner {
    scan_pattern: ScanPattern,
}

#[derive(Debug, Clone)]
enum ScanPattern {
    ZigZag, // Zickzack-Muster
}

impl DroneController {
    pub fn new(map: Map, num_drones: usize) -> Self {
        let mut drones = Vec::new();

        // Erstelle Drohnen an verschiedenen Startpositionen
        for i in 0..num_drones.min(2) {
            // Max 2 Drohnen
            let start_x = if i == 0 {
                0.0
            } else {
                (map.get_width() - 1) as f64
            };
            let start_y = 0.0;
            drones.push(Drone::new(i, start_x, start_y, 0.0));
        }

        let path_planner = PathPlanner::new(ScanPattern::ZigZag);

        DroneController {
            drones,
            map,
            measurements: Vec::new(),
            path_planner,
            assignments: HashMap::new(),
            last_update: Instant::now(),
            mission_start_time: None,
        }
    }

    pub fn start_mission(&mut self) {
        println!("🚁 Starting drone mapping mission!");
        self.mission_start_time = Some(Instant::now());

        // Starte alle Drohnen
        for drone in &mut self.drones {
            drone.take_off();
        }

        self.print_status();
    }

    pub fn update(&mut self) -> bool {
        let mut mission_complete = false;
        let now = Instant::now();

        // Sammle Messungen die abgeschlossen wurden
        let mut measurements_to_record = Vec::new();

        // Aktualisiere alle Drohnen
        for drone in &mut self.drones {
            if let Some(height) = drone.update() {
                // Höhenmessung abgeschlossen
                let (x, y) = drone.get_grid_position();
                measurements_to_record.push((x, y, height, drone.id));
            }

            // Starte automatisch Messung wenn Drohne bereit ist und noch keine Messung läuft
            if drone.should_start_measurement() && self.assignments.contains_key(&drone.id) {
                // Prüfe ob Position bereits gemessen wurde
                let (x, y) = drone.get_grid_position();
                if matches!(self.map.get_tile(x, y), Some(TileType::UnderMeasurement)) {
                    drone.measure_height();
                }
            }
        }

        // Verarbeite abgeschlossene Messungen
        for (x, y, height, drone_id) in measurements_to_record {
            self.record_measurement(x, y, height, drone_id);
        }

        // Nur alle 100ms neue Aufgaben zuweisen (verhindert Spam)
        if now.duration_since(self.last_update) >= Duration::from_millis(100) {
            self.last_update = now;

            // Weise neue Aufgaben zu
            self.assign_tasks();

            // Prüfe ob Mission abgeschlossen ist
            mission_complete = self.check_mission_complete();

            if mission_complete {
                self.complete_mission();
            }
        }

        mission_complete
    }

    fn assign_tasks(&mut self) {
        let unmeasured = self.map.get_unmeasured_positions();

        if unmeasured.is_empty() {
            return;
        }

        // Debug: Zeige noch zu messende Positionen
        if unmeasured.len() < 10 {
            // Nur wenn wenig übrig ist
            println!("🔍 Remaining positions to measure: {:?}", unmeasured);
        }

        // Sammle Aufgaben für Drohnen (verhindere doppelte Ziele)
        let mut task_assignments = Vec::new();
        let mut reserved_targets = Vec::new(); // Bereits reservierte Ziele in diesem Durchgang

        for i in 0..self.drones.len() {
            let drone = &self.drones[i];

            // Überspringe Drohnen die beschäftigt sind oder Akku niedrig haben
            if drone.is_busy() || drone.needs_recharge() {
                if drone.needs_recharge() && matches!(drone.get_state(), DroneState::Idle) {
                    println!(
                        "⚠️  Drone {} needs recharging (battery: {:.1}%)",
                        drone.id,
                        drone.get_battery_level() * 100.0
                    );
                }
                continue;
            }

            // Suche nächsten verfügbaren Messpunkt
            if let Some(target) =
                self.find_next_target_excluding(drone.id, &unmeasured, &reserved_targets)
            {
                let (target_x, target_y) = target;

                // Prüfe auf Kollisionen mit anderen Drohnen
                if !self.would_collide(drone.id, target_x, target_y) {
                    if matches!(drone.get_state(), DroneState::Idle) {
                        task_assignments.push((i, target_x, target_y));
                        reserved_targets.push((target_x, target_y)); // Reserviere dieses Ziel
                    }
                }
            }
        }

        // Führe Aufgabenzuweisungen aus
        for (drone_idx, target_x, target_y) in task_assignments {
            // Markiere Ziel als "in Bearbeitung"
            self.map
                .set_tile(target_x, target_y, TileType::UnderMeasurement);
            let drone_id = self.drones[drone_idx].id;
            self.assignments.insert(drone_id, (target_x, target_y));

            // Sende Drohne zu Ziel
            let target_x_f = target_x as f64;
            let target_y_f = target_y as f64;
            let flight_height = 10.0;

            if self.drones[drone_idx].fly_to(target_x_f, target_y_f, flight_height) {
                println!(
                    "📍 Drone {} assigned to measure position ({}, {})",
                    drone_id, target_x, target_y
                );
            }
        }
    }

    fn find_next_target_excluding(
        &self,
        drone_id: usize,
        unmeasured: &[(usize, usize)],
        excluded: &[(usize, usize)],
    ) -> Option<(usize, usize)> {
        if unmeasured.is_empty() {
            return None;
        }

        // Filtere bereits zugewiesene und reservierte Ziele aus
        let assigned_targets: Vec<(usize, usize)> = self.assignments.values().cloned().collect();
        let available: Vec<(usize, usize)> = unmeasured
            .iter()
            .filter(|pos| !assigned_targets.contains(pos) && !excluded.contains(pos))
            .cloned()
            .collect();

        if available.is_empty() {
            return None;
        }

        let drone = &self.drones[drone_id];
        let (drone_x, drone_y) = drone.get_grid_position();

        // Verwende Pfadplaner um nächstes Ziel zu finden
        self.path_planner
            .get_next_position(drone_x, drone_y, &available)
    }

    fn would_collide(&self, drone_id: usize, target_x: usize, target_y: usize) -> bool {
        // Prüfe ob bereits eine andere Drohne zu diesem Ziel unterwegs ist
        for (other_drone_id, (other_x, other_y)) in &self.assignments {
            if *other_drone_id != drone_id {
                // Verhindere exakt gleiche Zielposition
                if *other_x == target_x && *other_y == target_y {
                    return true;
                }
            }
        }

        // Prüfe auch aktuelle Positionen der Drohnen
        for other_drone in &self.drones {
            if other_drone.id != drone_id {
                let (other_x, other_y) = other_drone.get_grid_position();
                if other_x == target_x && other_y == target_y {
                    return true;
                }
            }
        }

        false
    }
    fn record_measurement(&mut self, x: usize, y: usize, height: f32, drone_id: usize) {
        // Speichere Messung
        let measurement = MeasurementPoint { height };
        self.measurements.push(measurement);

        // Aktualisiere Karte
        self.map.set_tile(x, y, TileType::Measured(height));

        // Entferne Zuweisung - WICHTIG: Drohne ist nun frei für nächste Aufgabe
        self.assignments.remove(&drone_id);

        println!(
            "✅ Position ({}, {}) measured: {:.2}m by drone {} - TASK COMPLETE",
            x, y, height, drone_id
        );
    }

    fn check_mission_complete(&self) -> bool {
        let unmeasured = self.map.get_unmeasured_positions();
        unmeasured.is_empty()
    }

    fn complete_mission(&mut self) {
        println!("🎉 Mission completed!");

        if let Some(start_time) = self.mission_start_time {
            let duration = start_time.elapsed();
            println!(
                "⏱️  Total mission time: {:.1} seconds",
                duration.as_secs_f64()
            );
        }

        println!("📊 Total measurements: {}", self.measurements.len());

        // Lande alle Drohnen
        for drone in &mut self.drones {
            if !matches!(drone.get_state(), DroneState::Landed | DroneState::Landing) {
                // Force idle state first, then land
                if !matches!(drone.get_state(), DroneState::Idle) {
                    println!(
                        "🛬 Forcing drone {} to land from state {:?}",
                        drone.id,
                        drone.get_state()
                    );
                }
                drone.land();
            }
        }

        // Zeige finale Karten
        self.print_final_results();
    }

    pub fn print_status(&self) {
        println!("\n=== DRONE CONTROLLER STATUS ===");
        println!("Active drones: {}", self.drones.len());

        for drone in &self.drones {
            let (x, y, z) = drone.get_position();
            println!(
                "Drone {}: State: {:?}, Position: ({:.1}, {:.1}, {:.1}), Battery: {:.1}%",
                drone.id,
                drone.get_state(),
                x,
                y,
                z,
                drone.get_battery_level() * 100.0
            );
        }

        println!("Measurements taken: {}", self.measurements.len());
        self.map.print_map();
    }

    fn print_final_results(&self) {
        println!("\n=== MISSION RESULTS ===");
        self.map.print_map();
        self.map.print_height_map();

        if !self.measurements.is_empty() {
            let heights: Vec<f32> = self.measurements.iter().map(|m| m.height).collect();
            let min_height = heights.iter().fold(f32::INFINITY, |a, &b| a.min(b));
            let max_height = heights.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
            let avg_height = heights.iter().sum::<f32>() / heights.len() as f32;

            println!("📈 Height Statistics:");
            println!("   Min: {:.2}m", min_height);
            println!("   Max: {:.2}m", max_height);
            println!("   Avg: {:.2}m", avg_height);
            println!("   Range: {:.2}m", max_height - min_height);
        }
    }
}

impl PathPlanner {
    fn new(pattern: ScanPattern) -> Self {
        PathPlanner {
            scan_pattern: pattern,
        }
    }

    fn get_next_position(
        &self,
        drone_x: usize,
        drone_y: usize,
        available: &[(usize, usize)],
    ) -> Option<(usize, usize)> {
        match self.scan_pattern {
            ScanPattern::ZigZag => self.zigzag_next(drone_x, drone_y, available),
        }
    }

    fn zigzag_next(
        &self,
        drone_x: usize,
        drone_y: usize,
        available: &[(usize, usize)],
    ) -> Option<(usize, usize)> {
        // Finde nächstgelegenen Punkt im Zickzack-Muster
        let mut best_target = None;
        let mut best_score = f64::INFINITY;

        for &(x, y) in available {
            // Berechne Distanz
            let dx = (x as i32 - drone_x as i32) as f64;
            let dy = (y as i32 - drone_y as i32) as f64;
            let distance = (dx * dx + dy * dy).sqrt();

            // Bevorzuge Positionen in der gleichen oder nächsten Reihe
            let row_bonus = if (y as i32 - drone_y as i32).abs() <= 1 {
                -5.0
            } else {
                0.0
            };
            let score = distance + row_bonus;

            if score < best_score {
                best_score = score;
                best_target = Some((x, y));
            }
        }

        best_target
    }
}
