
use crate::levels::advanced_generator::state::*;
use crate::levels::advanced_generator::reverse::ReverseSimulator;

pub struct MirrorReverseSimulator;

impl MirrorReverseSimulator {
    pub fn try_pull_with_mirror(state: &amp;SolverState, dir: Direction) -&gt; Option&lt;SolverState&gt; {
        let (dx, dy) = dir.to_delta();
        let new_player_pos = state.normalize_pos(state.player_pos.sub(dx, dy));

        if state.is_wall(new_player_pos) || !state.is_in_bounds(new_player_pos) {
            return None;
        }

        let mut new_state = state.clone();
        new_state.player_pos = new_player_pos;

        let mut mirror_boxes_moved = Vec::new();

        let box_pos = state.normalize_pos(state.player_pos);

        if let Some(box_to_pull) = state.get_box_at(box_pos) {
            let is_mirror = matches!(box_to_pull.box_type, BoxType::Mirror);

            let new_box_pos = state.normalize_pos(state.player_pos.add(dx, dy));

            if state.is_wall(new_box_pos) || !state.is_in_bounds(new_box_pos) {
                return None;
            }

            if state.get_box_at(new_box_pos).is_some() {
                return None;
            }

            let box_idx = new_state
                .boxes
                .iter()
                .position(|b| b.pos == box_to_pull.pos)
                .unwrap();

            new_state.boxes[box_idx].pos = new_box_pos;
            mirror_boxes_moved.push(box_idx);

            if is_mirror {
                if let Some(mirror_pos) = state.get_mirror_pos(box_to_pull.pos) {
                    if let Some(mirror_box) = state.get_box_at(mirror_pos) {
                        if matches!(mirror_box.box_type, BoxType::Mirror) {
                            let mirror_new_pos = state.normalize_pos(mirror_box.pos.add(dx, dy));

                            if state.is_wall(mirror_new_pos) || !state.is_in_bounds(mirror_new_pos) {
                                return None;
                            }

                            if state.get_box_at(mirror_new_pos).is_some()
                                &amp;&amp; !mirror_boxes_moved.contains(
                                    &amp;new_state
                                        .boxes
                                        .iter()
                                        .position(|b| b.pos == mirror_box.pos)
                                        .unwrap(),
                                )
                            {
                                return None;
                            }

                            let mirror_box_idx = new_state
                                .boxes
                                .iter()
                                .position(|b| b.pos == mirror_box.pos)
                                .unwrap();

                            new_state.boxes[mirror_box_idx].pos = mirror_new_pos;
                        }
                    }
                }
            }
        }

        Some(new_state)
    }

    pub fn random_pull_with_mirror(
        state: &amp;SolverState,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; Option&lt;SolverState&gt; {
        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        use rand::seq::SliceRandom;
        let mut shuffled = directions;
        shuffled.shuffle(rng);

        for &amp;dir in &amp;shuffled {
            if let Some(new_state) = Self::try_pull_with_mirror(state, dir) {
                return Some(new_state);
            }
        }

        None
    }

    pub fn simulate_reverse_with_mirror(
        mut state: SolverState,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; SolverState {
        let mut visited = std::collections::HashSet::new();
        visited.insert((state.player_pos, state.boxes.clone()));

        for _ in 0..steps {
            if let Some(new_state) = Self::random_pull_with_mirror(&amp;state, rng) {
                let key = (new_state.player_pos, new_state.boxes.clone());
                if !visited.contains(&amp;key) {
                    visited.insert(key);
                    state = new_state;
                }
            }
        }

        state
    }
}

