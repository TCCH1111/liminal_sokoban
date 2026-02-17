
use crate::levels::advanced_generator::state::*;

pub struct ReverseSimulator;

impl ReverseSimulator {
    pub fn try_pull(state: &amp;SolverState, dir: Direction) -&gt; Option&lt;SolverState&gt; {
        let (dx, dy) = dir.to_delta();
        let new_player_pos = state.normalize_pos(state.player_pos.sub(dx, dy));

        if state.is_wall(new_player_pos) || !state.is_in_bounds(new_player_pos) {
            return None;
        }

        let mut new_state = state.clone();
        new_state.player_pos = new_player_pos;

        let box_pos = state.normalize_pos(state.player_pos);

        if let Some(box_to_pull) = state.get_box_at(box_pos) {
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
        }

        Some(new_state)
    }

    pub fn random_pull(state: &amp;SolverState, rng: &amp;mut impl rand::Rng) -&gt; Option&lt;SolverState&gt; {
        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        let mut shuffled = directions;
        use rand::seq::SliceRandom;
        shuffled.shuffle(rng);

        for &amp;dir in &amp;shuffled {
            if let Some(new_state) = Self::try_pull(state, dir) {
                return Some(new_state);
            }
        }

        None
    }

    pub fn simulate_reverse(
        mut state: SolverState,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; SolverState {
        let mut visited = std::collections::HashSet::new();
        visited.insert((state.player_pos, state.boxes.clone()));

        for _ in 0..steps {
            if let Some(new_state) = Self::random_pull(&amp;state, rng) {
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

