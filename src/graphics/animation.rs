use bevy::prelude::*;
use bevy_tweening::Lens;



#[derive(Debug, Copy, Clone, PartialEq)]
pub struct PositionLens {
    pub start: Vec3,
    pub end: Vec3,
}

impl Lens<Transform> for PositionLens {
    fn lerp(&mut self, mut target: Mut<Transform>, ratio: f32) {
        target.translation = self.start + (self.end - self.start) * ratio;
    }
}