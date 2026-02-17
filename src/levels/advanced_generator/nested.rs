
use crate::levels::advanced_generator::state::*;
use crate::levels::data::LevelData;

pub struct NestedLevelGenerator;

impl NestedLevelGenerator {
    pub fn generate_inner_level(
        width: i32,
        height: i32,
        world: u32,
        level: u32,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; LevelData {
        let mut state = SolverState::new(width, height);

        for x in 0..width {
            state.walls.insert(GridPos::new(x, 0));
            state.walls.insert(GridPos::new(x, height - 1));
        }
        for y in 0..height {
            state.walls.insert(GridPos::new(0, y));
            state.walls.insert(GridPos::new(width - 1, y));
        }

        state.targets.insert(GridPos::new(width - 2, height - 2));

        state.player_pos = GridPos::new(width - 2, height - 2);
        state.boxes.push(BoxInstance::new(
            GridPos::new(width - 3, height - 2),
            BoxType::Normal,
        ));

        use crate::levels::advanced_generator::mirror::MirrorReverseSimulator;
        state = MirrorReverseSimulator::simulate_reverse_with_mirror(state, 200, rng);

        let mut layout = Vec::with_capacity(height as usize);
        for y in 0..height {
            let mut row = String::with_capacity(width as usize);
            for x in 0..width {
                let pos = GridPos::new(x, y);
                let c = if state.walls.contains(&amp;pos) {
                    '#'
                } else if state.player_pos == pos {
                    'P'
                } else if state.boxes.iter().any(|b| b.pos == pos) {
                    'B'
                } else if state.targets.contains(&amp;pos) {
                    'T'
                } else {
                    '.'
                };
                row.push(c);
            }
            layout.push(row);
        }

        LevelData {
            world,
            level,
            name: format!("Inner Level {}-{}", world, level),
            description: "A level inside a box".to_string(),
            layout,
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: None,
            is_hidden: true,
        }
    }

    pub fn generate_outer_level(
        inner_world: u32,
        inner_level: u32,
        outer_world: u32,
        outer_level: u32,
        width: i32,
        height: i32,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; LevelData {
        let mut state = SolverState::new(width, height);

        for x in 0..width {
            state.walls.insert(GridPos::new(x, 0));
            state.walls.insert(GridPos::new(x, height - 1));
        }
        for y in 0..height {
            state.walls.insert(GridPos::new(0, y));
            state.walls.insert(GridPos::new(width - 1, y));
        }

        state.targets.insert(GridPos::new(width - 2, height - 2));

        state.player_pos = GridPos::new(width - 2, height - 2);
        state.boxes.push(BoxInstance::new(
            GridPos::new(width - 3, height - 2),
            BoxType::Entrance {
                inner_world,
                inner_level,
            },
        ));

        use crate::levels::advanced_generator::mirror::MirrorReverseSimulator;
        state = MirrorReverseSimulator::simulate_reverse_with_mirror(state, 150, rng);

        let mut layout = Vec::with_capacity(height as usize);
        for y in 0..height {
            let mut row = String::with_capacity(width as usize);
            for x in 0..width {
                let pos = GridPos::new(x, y);
                let c = if state.walls.contains(&amp;pos) {
                    '#'
                } else if state.player_pos == pos {
                    'P'
                } else if let Some(box_inst) = state.boxes.iter().find(|b| b.pos == pos) {
                    match box_inst.box_type {
                        BoxType::Entrance { .. } =&gt; 'E',
                        _ =&gt; 'B',
                    }
                } else if state.targets.contains(&amp;pos) {
                    'T'
                } else {
                    '.'
                };
                row.push(c);
            }
            layout.push(row);
        }

        LevelData {
            world: outer_world,
            level: outer_level,
            name: format!("Nested Puzzle {}-{}", outer_world, outer_level),
            description: "Push the entrance box to go inside!".to_string(),
            layout,
            has_horizontal_loop: false,
            has_vertical_loop: false,
            mirror_axis_x: None,
            mirror_axis_y: None,
            inner_level: Some((inner_world, inner_level)),
            is_hidden: false,
        }
    }
}

