pub mod controller;
pub mod physics;

use crate::core::entity::Entity;
use crate::core::grid::{Grid, Position};
use crate::core::phenomena::{RadarPing, Singularity};
use crate::utils::fence::ElectricFence;
use std::collections::VecDeque;

#[derive(Clone)]
pub struct Engine {
    pub(crate) grid: Grid,
    pub(crate) entities: Vec<Entity>,
    pub(crate) paused: bool,
    pub(crate) tick_count: u64,
    pub(crate) fossil_record: VecDeque<Vec<Entity>>,
    pub(crate) fence: ElectricFence,
    pub(crate) singularities: Vec<Singularity>,
    pub(crate) radar_pings: Vec<RadarPing>,
}

impl Engine {
    pub fn new(grid: Grid) -> Self {
        Self {
            grid,
            entities: Vec::new(),
            paused: false,
            tick_count: 0,
            fossil_record: VecDeque::new(),
            fence: ElectricFence::new(),
            singularities: Vec::new(),
            radar_pings: Vec::new(),
        }
    }

    pub fn grid(&self) -> &Grid {
        &self.grid
    }

    pub fn fence(&self) -> &ElectricFence {
        &self.fence
    }

    pub fn fence_mut(&mut self) -> &mut ElectricFence {
        &mut self.fence
    }

    pub fn add_entity(&mut self, entity: Entity) {
        self.entities.push(entity);
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn unpause(&mut self) {
        self.paused = false;
    }

    pub fn play(&mut self) {
        self.paused = false;
    }

    pub fn pause(&mut self) {
        self.paused = true;
    }

    pub fn radar_pings(&self) -> &[RadarPing] {
        &self.radar_pings
    }

    pub fn spawn_radar_ping(&mut self, grid_x: f32, grid_y: f32) {
        self.radar_pings.push(RadarPing::new(
            Position::new(grid_x, grid_y),
            self.tick_count as usize,
            2.0,
            80.0,
        ));
    }

    pub fn singularities(&self) -> &[Singularity] {
        &self.singularities
    }

    pub fn spawn_singularity(&mut self, grid_x: f32, grid_y: f32) {
        self.singularities.push(Singularity::new(
            Position::new(grid_x, grid_y),
            50.0,
            self.tick_count as usize,
            100,
        ));
    }

    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    #[tracing::instrument(skip(self), name = "randomize_visuals")]
    pub fn randomize_entity_visuals(&mut self) {
        tracing::info!("Randomizing entity visuals for {} entities", self.entities.len());
        use crate::core::visuals::Shape;
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let shapes = [
            Shape::Dot, Shape::Diamond, Shape::Star, Shape::Triangle, Shape::Hexagon, Shape::Square,
            Shape::Cross, Shape::Clover, Shape::Spade, Shape::Heart, Shape::Vortex, Shape::Snowflake,
            Shape::Sparkle, Shape::Sun, Shape::Moon, Shape::Meteor, Shape::Target, Shape::Infinity,
        ];
        let colors = [
            crate::constants::colors::WHITE, crate::constants::colors::RED,
            crate::constants::colors::GREEN, crate::constants::colors::BLUE,
            crate::constants::colors::CYAN, crate::constants::colors::MAGENTA,
            crate::constants::colors::YELLOW, crate::constants::colors::ORANGE,
            crate::constants::colors::PURPLE, crate::constants::colors::TEAL,
            crate::constants::colors::NAVY, crate::constants::colors::LIME,
            crate::constants::colors::PINK, crate::constants::colors::GOLD,
        ];
        for ent in self.entities.iter_mut() {
            ent.set_shape(shapes[rng.gen_range(0..shapes.len())]);
            ent.set_base_color(colors[rng.gen_range(0..colors.len())]);
            if rng.gen_bool(0.3) {
                ent.reset_custom_gradient();
            } else {
                let color_points = vec![
                    colors[rng.gen_range(0..colors.len())],
                    colors[rng.gen_range(0..colors.len())],
                ];
                ent.apply_custom_gradient(crate::utils::gradient::generate_gradient(
                    &color_points,
                    10,
                ));
            }
        }
    }

    #[tracing::instrument(skip(self), name = "reset_visuals")]
    pub fn reset_entity_visuals(&mut self) {
        tracing::debug!("Resetting all entity visual styles back to default generic dot.");
        for ent in self.entities.iter_mut() {
            ent.reset_visuals();
        }
    }

    #[tracing::instrument(skip(self), name = "add_entities")]
    pub fn add_entities(&mut self, count: usize) {
        tracing::info!("Injecting {} dynamic entities into the physics engine matrix.", count);
        use rand::Rng;
        let mut rng = rand::thread_rng();
        for _ in 0..count {
            let next_id = self.entities.len() as u64 + 1;
            let mut ent = Entity::new(
                next_id,
                crate::core::grid::Position::new(
                    rng.gen_range(0.0..self.grid.width() as f32),
                    rng.gen_range(0.0..self.grid.height() as f32),
                ),
                crate::core::genetics::Genome::new_random(10),
            );
            ent.set_velocity(crate::core::grid::Velocity::new(
                rng.gen_range(-1.0..1.0),
                rng.gen_range(-1.0..1.0),
            ));
            self.entities.push(ent);
        }
    }

    #[tracing::instrument(skip(self), name = "remove_entities")]
    pub fn remove_entities(&mut self, count: usize) {
        tracing::warn!("Gracefully culling {} entities from the matrix.", count);
        for _ in 0..count {
            if self.entities.pop().is_none() {
                tracing::debug!("Matrix is empty. Stopped culling early.");
                break;
            }
        }
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn reset(&mut self) {
        self.entities.clear();
        self.singularities.clear();
        self.radar_pings.clear();
        self.tick_count = 0;
        self.fossil_record.clear();
        self.paused = false;
    }

    #[tracing::instrument(skip(self), name = "step_forward")]
    pub fn step_forward(&mut self) {
        tracing::debug!("Forced manual tick step forward.");
        self.tick_internal();
    }

    #[tracing::instrument(skip(self), name = "step_backward")]
    pub fn step_backward(&mut self) {
        tracing::info!("Rewinding time matrix into the fossil record. Enforcing hard pause.");
        self.paused = true;
        if let Some(previous_entities) = self.fossil_record.pop_back() {
            self.entities = previous_entities;
            self.tick_count = self.tick_count.saturating_sub(1);
            tracing::trace!("Re-instantiated {} entities from tick {}", self.entities.len(), self.tick_count);
        } else {
            tracing::warn!("Fossil record exhausted. Cannot step backwards.");
        }
    }

    #[tracing::instrument(skip(self), name = "save_snapshot")]
    pub(crate) fn save_snapshot(&mut self) {
        self.fossil_record.push_back(self.entities.clone());
        if self.fossil_record.len() > 1000 {
            self.fossil_record.pop_front();
        }
        tracing::trace!("Snapshot saved. Trace history at {} frames.", self.fossil_record.len());
    }

    pub fn tick(&mut self) {
        if !self.paused {
            self.tick_internal();
        }
    }
}
