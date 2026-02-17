use bevy::prelude::*;
use crate::grid::components::{BoxImprint, BoxObj, FloorType};

pub mod animation;
pub mod camera;

pub struct GraphicsPlugin;

impl Plugin for GraphicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, camera::setup_camera)
           .add_systems(Update, update_box_glow)
           .add_systems(Update, pulse_altar_floor)
           .add_systems(Update, ambient_pulse_effect);
           
    }
}

#[derive(Component)]
pub struct GlowEffect {
    pub base_color: Color,
    pub glow_intensity: f32,
}

#[derive(Component)]
pub struct PulseEffect {
    pub speed: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub time: f32,
}

fn update_box_glow(
    mut query: Query<(&BoxImprint, &mut MeshMaterial3d<StandardMaterial>), With<BoxObj>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (imprint, material_handle) in query.iter_mut() {
        if let Some(material) = materials.get_mut(&material_handle.0) {
            match imprint {
                BoxImprint::Mirror => {
                    material.base_color = Color::srgb(0.9, 0.2, 0.2);
                    material.emissive = LinearRgba::new(0.5, 0.0, 0.0, 1.0);
                }
                BoxImprint::Split => {
                    material.base_color = Color::srgb(0.2, 0.4, 0.9);
                    material.emissive = LinearRgba::new(0.0, 0.2, 0.5, 1.0);
                }
                BoxImprint::Recall => {
                    material.base_color = Color::srgb(0.8, 0.2, 0.9);
                    material.emissive = LinearRgba::new(0.4, 0.0, 0.5, 1.0);
                }
                BoxImprint::Loop => {
                    material.base_color = Color::srgb(0.2, 0.8, 0.4);
                    material.emissive = LinearRgba::new(0.0, 0.4, 0.2, 1.0);
                }
                BoxImprint::Entrance => {
                    material.base_color = Color::srgb(0.9, 0.8, 0.2);
                    material.emissive = LinearRgba::new(0.5, 0.3, 0.0, 1.0);
                }
                BoxImprint::None => {
                    material.base_color = Color::srgb(0.6, 0.5, 0.3);
                    material.emissive = LinearRgba::new(0.0, 0.0, 0.0, 1.0);
                }
            }
        }
    }
}

fn pulse_altar_floor(
    mut query: Query<(&FloorType, &mut Transform)>,
    time: Res<Time>,
) {
    let elapsed = time.elapsed_secs();
    
    for (floor_type, mut transform) in query.iter_mut() {
        match floor_type {
            FloorType::ImprintAltar(imprint) => {
                let speed = match imprint {
                    BoxImprint::Mirror => 2.0,
                    BoxImprint::Split => 1.5,
                    BoxImprint::Recall => 1.0,
                    BoxImprint::Loop => 2.5,
                    BoxImprint::Entrance => 0.8,
                    _ => 1.0,
                };
                let scale = 1.0 + (elapsed * speed).sin() * 0.05;
                transform.scale = Vec3::new(scale, 1.0, scale);
            }
            FloorType::PurificationPool => {
                let scale = 1.0 + (elapsed * 1.5).sin() * 0.03;
                transform.scale = Vec3::new(scale, 1.0, scale);
            }
            _ => {}
        }
    }
}

fn ambient_pulse_effect(
    mut query: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
) {
    let elapsed = time.elapsed_secs();
    let pulse_value = (elapsed * 0.5).sin() * 0.02 + 0.98;
    
    for material_handle in query.iter_mut() {
        if let Some(material) = materials.get_mut(&material_handle.0) {
            // 轻微的环境光脉动效果
            material.base_color = material.base_color.with_saturation(pulse_value);
        }
    }
}

