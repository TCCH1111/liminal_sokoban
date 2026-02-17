
use crate::levels::advanced_generator::state::*;
use crate::levels::data::LevelData;
use crate::levels::advanced_generator::mirror::MirrorReverseSimulator;
use crate::levels::advanced_generator::loop_space::LoopSpaceSimulator;
use crate::levels::advanced_generator::nested::NestedLevelGenerator;

pub struct AdvancedPresets;

impl AdvancedPresets {
    pub fn generate_mirror_puzzle(
        width: i32,
        height: i32,
        mirror_axis: i32,
        world: u32,
        level: u32,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; LevelData {
        let mut state = SolverState::new(width, height);
        state.mirror_axis_x = Some(mirror_axis);

        for x in 0..width {
            state.walls.insert(GridPos::new(x, 0));
            state.walls.insert(GridPos::new(x, height - 1));
        }
        for y in 0..height {
            state.walls.insert(GridPos::new(0, y));
            state.walls.insert(GridPos::new(width - 1, y));
        }

        state.targets.insert(GridPos::new(1, height - 2));
        state.targets.insert(GridPos::new(width - 2, height - 2));

        state.player_pos = GridPos::new(1, height - 2);
        state.boxes.push(BoxInstance::new(
            GridPos::new(2, height - 2),
            BoxType::Mirror,
        ));
        state.boxes.push(BoxInstance::new(
            GridPos::new(width - 3, height - 2),
            BoxType::Mirror,
        ));

        state = MirrorReverseSimulator::simulate_reverse_with_mirror(state, steps, rng);

        Self::state_to_level_data(state, world, level, "Mirror Puzzle")
    }

    pub fn generate_loop_space(
        width: i32,
        height: i32,
        horizontal_loop: bool,
        vertical_loop: bool,
        world: u32,
        level: u32,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; LevelData {
        let mut state = SolverState::new(width, height);
        state.has_horizontal_loop = horizontal_loop;
        state.has_vertical_loop = vertical_loop;

        if !horizontal_loop {
            for y in 0..height {
                state.walls.insert(GridPos::new(0, y));
                state.walls.insert(GridPos::new(width - 1, y));
            }
        }

        if !vertical_loop {
            for x in 0..width {
                state.walls.insert(GridPos::new(x, 0));
                state.walls.insert(GridPos::new(x, height - 1));
            }
        }

        state.targets.insert(GridPos::new(width / 2, height / 2));

        state.player_pos = GridPos::new(width / 2, height / 2);
        state.boxes.push(BoxInstance::new(
            GridPos::new(width / 2 + 1, height / 2),
            BoxType::Normal,
        ));

        state = LoopSpaceSimulator::simulate_reverse_with_loop(state, steps, rng);

        Self::state_to_level_data(state, world, level, "Looping Space")
    }

    pub fn generate_nested_pair(
        outer_world: u32,
        outer_level: u32,
        inner_world: u32,
        inner_level: u32,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; (LevelData, LevelData) {
        let inner = NestedLevelGenerator::generate_inner_level(8, 6, inner_world, inner_level, rng);
        let outer = NestedLevelGenerator::generate_outer_level(
            inner_world, inner_level, outer_world, outer_level, 10, 8, rng,
        );
        (outer, inner)
    }

    fn state_to_level_data(
        state: SolverState,
        world: u32,
        level: u32,
        base_name: &amp;str,
    ) -&gt; LevelData {
        let mut layout = Vec::with_capacity(state.map_height as usize);
        for y in 0..state.map_height {
            let mut row = String::with_capacity(state.map_width as usize);
            for x in 0..state.map_width {
                let pos = GridPos::new(x, y);
                let c = if state.walls.contains(&amp;pos) {
                    '#'
                } else if state.player_pos == pos {
                    'P'
                } else if let Some(box_inst) = state.boxes.iter().find(|b| b.pos == pos) {
                    match box_inst.box_type {
                        BoxType::Mirror =&gt; 'X',
                        BoxType::Split =&gt; 'Y',
                        BoxType::Entrance { .. } =&gt; 'E',
                        BoxType::Recall =&gt; 'R',
                        BoxType::Normal =&gt; 'B',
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
            world,
            level,
            name: format!("{} {}-{}", base_name, world, level),
            description: format!("Generated {} level", base_name),
            layout,
            has_horizontal_loop: state.has_horizontal_loop,
            has_vertical_loop: state.has_vertical_loop,
            mirror_axis_x: state.mirror_axis_x,
            mirror_axis_y: state.mirror_axis_y,
            inner_level: None,
            is_hidden: false,
        }
    }
}

