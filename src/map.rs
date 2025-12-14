#[derive(Debug, Clone, Copy)]
pub enum TileType {
    Initial,
    Obstacle,
    UnderMeasurement,
    Measured(f32),
}

#[derive(Debug)]
pub struct Map {
    width: usize,
    height: usize,
    data: Vec<Vec<TileType>>,
}

#[derive(Debug, Clone)]
pub struct MeasurementPoint {
    pub height: f32,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        let data = vec![vec![TileType::Initial; width]; height];
        Map {
            width,
            height,
            data,
        }
    }

    pub fn get_width(&self) -> usize {
        self.width
    }

    pub fn set_tile(&mut self, x: usize, y: usize, tile: TileType) {
        if x < self.width && y < self.height {
            self.data[y][x] = tile;
        }
    }

    pub fn get_tile(&self, x: usize, y: usize) -> Option<&TileType> {
        if x < self.width && y < self.height {
            Some(&self.data[y][x])
        } else {
            None
        }
    }

    pub fn get_unmeasured_positions(&self) -> Vec<(usize, usize)> {
        let mut positions = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                if matches!(
                    self.data[y][x],
                    TileType::Initial | TileType::UnderMeasurement
                ) {
                    positions.push((x, y));
                }
            }
        }
        positions
    }

    pub fn get_completion_percentage(&self) -> f32 {
        let total_tiles = (self.width * self.height) as f32;
        let mut measured_count = 0;
        let mut obstacle_count = 0;

        for row in &self.data {
            for tile in row {
                match tile {
                    TileType::Measured(_) => measured_count += 1,
                    TileType::Obstacle => obstacle_count += 1,
                    _ => {}
                }
            }
        }

        let measurable_tiles = total_tiles - obstacle_count as f32;
        if measurable_tiles > 0.0 {
            (measured_count as f32 / measurable_tiles) * 100.0
        } else {
            100.0
        }
    }

    pub fn print_map(&self) {
        println!(
            "Map ({}x{}) - Completion: {:.1}%",
            self.width,
            self.height,
            self.get_completion_percentage()
        );
        println!("Legend: . = Unmeasured, X = Obstacle, M = Under Measurement, O = Measured");

        for row in &self.data {
            for tile in row {
                let symbol = match tile {
                    TileType::Initial => ".",
                    TileType::Obstacle => "X",
                    TileType::UnderMeasurement => "M",
                    TileType::Measured(_) => "O",
                };
                print!("{}", symbol);
            }
            println!();
        }
        println!();
    }

    pub fn print_height_map(&self) {
        println!("Height Map:");
        for row in &self.data {
            for tile in row {
                let display = match tile {
                    TileType::Measured(height) => format!("{:4.1}", height),
                    TileType::Obstacle => "  XX".to_string(),
                    _ => "   .".to_string(),
                };
                print!("{}", display);
            }
            println!();
        }
        println!();
    }
}
