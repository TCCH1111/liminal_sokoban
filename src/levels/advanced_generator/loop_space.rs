
use crate::levels::advanced_generator::state::*;
use crate::levels::advanced_generator::mirror::MirrorReverseSimulator;

pub struct LoopSpaceSimulator;

impl LoopSpaceSimulator {
    pub fn try_pull_with_loop(state: &amp;SolverState, dir: Direction) -&gt; Option&lt;SolverState&gt; {
        MirrorReverseSimulator::try_pull_with_mirror(state, dir)
    }

    pub fn random_pull_with_loop(
        state: &amp;SolverState,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; Option&lt;SolverState&gt; {
        MirrorReverseSimulator::random_pull_with_mirror(state, rng)
    }

    pub fn simulate_reverse_with_loop(
        mut state: SolverState,
        steps: usize,
        rng: &amp;mut impl rand::Rng,
    ) -&gt; SolverState {
        let mut visited = std::collections::HashSet::new();
        visited.insert((state.player_pos, state.boxes.clone()));

        for _ in 0..steps {
            if let Some(new_state) = Self::random_pull_with_loop(&amp;state, rng) {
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

