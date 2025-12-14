mod map;
use crate::map::{Map, TileType};

mod drone;
mod controller;
use crate::controller::DroneController;

use rand::Rng;
use std::thread;
use std::time::Duration;

const X_SIZE: usize = 12;
const Y_SIZE: usize = 8;

fn main() {
    println!("🚁 Advanced Drone Terrain Mapper v1.0");
    println!("=====================================");

    let mut map = Map::new(X_SIZE, Y_SIZE);
    
    // Erstelle zufällige Hindernisse
    let mut rng = rand::rng();
    let obstacle_count = rng.random_range(3..8);
    
    println!("🗺️  Generating map with {} obstacles...", obstacle_count);
    
    for _ in 0..obstacle_count {
        loop {
            let x: usize = rng.random_range(0..X_SIZE);
            let y: usize = rng.random_range(0..Y_SIZE);
            if let Some(tile) = map.get_tile(x, y) {
                if matches!(tile, TileType::Initial) {
                    map.set_tile(x, y, TileType::Obstacle);
                    break;
                }
            }
        }
    }

    println!("Initial map:");
    map.print_map();

    // Frage Benutzer nach Anzahl Drohnen
    println!("How many drones do you want to use? (1-2): ");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read input");
    let num_drones: usize = input.trim().parse().unwrap_or(1).min(2).max(1);
    
    println!("🚁 Initializing {} drone(s)...", num_drones);
    
    // Erstelle Drohnensteuerung
    let mut controller = DroneController::new(map, num_drones);
    
    // Starte Mission
    controller.start_mission();
    
    // Hauptschleife
    println!("🎮 Mission running... (Press Ctrl+C to stop)");
    let mut update_counter = 0;
    
    loop {
        let mission_complete = controller.update();
        
        // Zeige Status alle 50 Updates (ca. alle 5 Sekunden)
        update_counter += 1;
        if update_counter % 50 == 0 {
            controller.print_status();
        }
        
        if mission_complete {
            break;
        }
        
        // 100ms Pause zwischen Updates
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("\n🎉 Mission completed successfully!");
    println!("📊 Final results:");
    controller.print_status();
}
