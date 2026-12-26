impl Solution {
    const MAX_INPUT: usize = 100;

    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut states = [false; Self::MAX_INPUT + 1];

        for bulb in bulbs.into_iter() {
            states[bulb as usize] = !states[bulb as usize];
        }

        states.into_iter()
              .enumerate()
              .filter(|(_, state)| *state)
              .map(|(i, _)| i as i32)
              .collect::<Vec<_>>()
    }
}
