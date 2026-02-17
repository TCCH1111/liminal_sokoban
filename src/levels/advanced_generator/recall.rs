
use crate::levels::advanced_generator::state::*;
use crate::levels::advanced_generator::mirror::MirrorReverseSimulator;

pub struct RecallSimulator;

impl RecallSimulator {
    pub fn try_pull_with_recall(
        state: &amp;SolverState,
        dir: Direction,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; Option&lt;SolverState&gt; {
        let normal_pull = MirrorReverseSimulator::try_pull_with_mirror(state, dir);

        if normal_pull.is_some() {
            return normal_pull;
        }

        if state.recall_snapshot.is_none() {
            return None;
        }

        if rng.gen_bool(0.1) {
            let recall_box = state.boxes.iter().find(|b| matches!(b.box_type, BoxType::Recall));
            if let Some(recall_box) = recall_box {
                let mut new_state = state.clone();

                let snapshot_pos = state.recall_snapshot.unwrap();
                let box_idx = new_state.boxes.iter().position(|b| b.pos == recall_box.pos).unwrap();
                new_state.boxes[box_idx].pos = snapshot_pos;
                new_state.recall_snapshot = None;

                return Some(new_state);
            }
        }

        None
    }

    pub fn simulate_reverse_with_recall(
        mut state: SolverState,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; SolverState {
        let mut visited = std::collections::HashSet::new();
        visited.insert((state.player_pos, state.boxes.clone()));

        let has_recall_box = state.boxes.iter().any(|b| matches!(b.box_type, BoxType::Recall));

        for _ in 0..steps {
            if let Some(new_state) = Self::random_step_with_recall(&amp;state, rng) {
                let key = (new_state.player_pos, new_state.boxes.clone());
                if !visited.contains(&amp;key) {
                    visited.insert(key);
                    state = new_state;
                }
            }
        }

        state
    }

    fn random_step_with_recall(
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
            if let Some(new_state) = Self::try_pull_with_recall(state, dir, rng) {
                return Some(new_state);
            }
        }

        if state.recall_snapshot.is_none() {
            if let Some(recall_box) = state.boxes.iter().find(|b| matches!(b.box_type, BoxType::Recall)) {
                if rng.gen_bool(0.15) {
                    let mut new_state = state.clone();
                    new_state.recall_snapshot = Some(recall_box.pos);
                    return Some(new_state);
                }
            }
        }

        None
    }
}

