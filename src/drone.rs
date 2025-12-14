use rand::Rng;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq)]
pub enum DroneState {
    Idle,
    TakingOff,
    Flying,
    Landing,
    Landed,
    Measuring,
}

#[derive(Debug, Clone)]
pub struct DroneCommand {
    pub target_x: f64,
    pub target_y: f64,
    pub target_z: f64,
}

pub struct Drone {
    pub id: usize,
    pos_x: f64,
    pos_y: f64,
    pos_z: f64,
    state: DroneState,
    operation_start_time: Option<Instant>,
    current_command: Option<DroneCommand>,
    battery_level: f32, // 0.0 bis 1.0
}

impl Drone {
    pub fn new(id: usize, pos_x: f64, pos_y: f64, pos_z: f64) -> Self {
        Drone {
            id,
            pos_x,
            pos_y,
            pos_z,
            state: DroneState::Landed,
            operation_start_time: None,
            current_command: None,
            battery_level: 1.0,
        }
    }

    pub fn get_state(&self) -> &DroneState {
        &self.state
    }

    pub fn get_position(&self) -> (f64, f64, f64) {
        (self.pos_x, self.pos_y, self.pos_z)
    }

    pub fn get_grid_position(&self) -> (usize, usize) {
        (self.pos_x.round() as usize, self.pos_y.round() as usize)
    }

    pub fn is_busy(&self) -> bool {
        !matches!(self.state, DroneState::Idle | DroneState::Landed)
    }

    pub fn get_battery_level(&self) -> f32 {
        self.battery_level
    }

    // Startet die Drohne (4 Sekunden)
    pub fn take_off(&mut self) -> bool {
        if matches!(self.state, DroneState::Landed) {
            self.state = DroneState::TakingOff;
            self.operation_start_time = Some(Instant::now());
            println!("Drone {} starting takeoff...", self.id);
            true
        } else {
            false
        }
    }

    // Landet die Drohne (4 Sekunden)
    pub fn land(&mut self) -> bool {
        if !matches!(self.state, DroneState::Landed | DroneState::Landing) {
            self.state = DroneState::Landing;
            self.operation_start_time = Some(Instant::now());
            self.current_command = None; // Cancel any pending commands
            println!("Drone {} starting landing...", self.id);
            true
        } else {
            false
        }
    }

    // Fliegt zu Position (1 Sekunde)
    pub fn fly_to(&mut self, x: f64, y: f64, z: f64) -> bool {
        if matches!(self.state, DroneState::Idle) {
            self.current_command = Some(DroneCommand {
                target_x: x,
                target_y: y,
                target_z: z,
            });
            self.state = DroneState::Flying;
            self.operation_start_time = Some(Instant::now());
            println!(
                "Drone {} flying to ({:.1}, {:.1}, {:.1})...",
                self.id, x, y, z
            );
            true
        } else {
            false
        }
    }

    // Misst die Höhe am aktuellen Ort
    pub fn measure_height(&mut self) -> bool {
        if matches!(self.state, DroneState::Idle) {
            self.state = DroneState::Measuring;
            self.operation_start_time = Some(Instant::now());
            println!("Drone {} measuring height...", self.id);
            true
        } else {
            false
        }
    }

    // Simuliert Höhenmessung basierend auf Position
    fn simulate_height_measurement(&self) -> f32 {
        let mut rng = rand::rng();
        // Basis-Höhe basierend auf Position (simuliert Hügel/Täler)
        let base_height = (self.pos_x * 0.3).sin() * (self.pos_y * 0.2).cos() * 5.0;
        // Zufälliges Rauschen hinzufügen
        let noise = rng.random_range(-0.5..0.5);
        ((base_height + noise + 10.0) as f32).max(0.0) // Mindesthöhe 0.0
    }

    // Aktualisiert die Drohne und gibt zurück ob eine Operation abgeschlossen wurde
    pub fn update(&mut self) -> Option<f32> {
        if let Some(start_time) = self.operation_start_time {
            let elapsed = start_time.elapsed();

            match self.state {
                DroneState::TakingOff => {
                    if elapsed >= Duration::from_secs(4) {
                        self.state = DroneState::Idle;
                        self.operation_start_time = None;
                        self.pos_z = 10.0; // Flughöhe
                        println!("Drone {} takeoff completed!", self.id);
                    }
                }
                DroneState::Landing => {
                    if elapsed >= Duration::from_secs(4) {
                        self.state = DroneState::Landed;
                        self.operation_start_time = None;
                        self.pos_z = 0.0; // Am Boden
                        println!("Drone {} landing completed!", self.id);
                    }
                }
                DroneState::Flying => {
                    if elapsed >= Duration::from_millis(100) {
                        if let Some(cmd) = &self.current_command {
                            self.pos_x = cmd.target_x;
                            self.pos_y = cmd.target_y;
                            self.pos_z = cmd.target_z;
                        }
                        self.state = DroneState::Idle;
                        self.operation_start_time = None;
                        self.current_command = None;
                        self.battery_level = (self.battery_level - 0.002).max(0.0);
                        println!(
                            "Drone {} arrived at position ({:.1}, {:.1}, {:.1}) - ready to measure!",
                            self.id, self.pos_x, self.pos_y, self.pos_z
                        );
                    }
                }
                DroneState::Measuring => {
                    if elapsed >= Duration::from_millis(500) {
                        // Messung dauert 0.5s
                        let height = self.simulate_height_measurement();
                        self.state = DroneState::Idle;
                        self.operation_start_time = None;
                        self.battery_level = (self.battery_level - 0.001).max(0.0);
                        println!("Drone {} measured height: {:.2}m", self.id, height);
                        return Some(height);
                    }
                }
                _ => {}
            }
        }
        None
    }

    pub fn needs_recharge(&self) -> bool {
        self.battery_level < 0.1
    }

    pub fn should_start_measurement(&self) -> bool {
        matches!(self.state, DroneState::Idle) && self.pos_z > 0.0 // Nur wenn in der Luft
    }
}
