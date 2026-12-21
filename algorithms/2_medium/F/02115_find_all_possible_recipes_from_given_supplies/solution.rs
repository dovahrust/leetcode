use std::collections::HashSet;

impl Solution {
    pub fn find_all_recipes(
        mut recipes: Vec<String>,
        mut ingredients: Vec<Vec<String>>,
        supplies: Vec<String>
    ) -> Vec<String> {
        let mut res: Vec<String> = Vec::new();
        let mut set: HashSet<String> = HashSet::with_capacity(4 * (recipes.len() + supplies.len()));

        for s in supplies { set.insert(s); }

        loop {
            let mut i: usize = 0;
            let mut has_update = false;

            while i < ingredients.len() {
                while let Some(v) = ingredients[i].last() && set.contains(v) {
                    ingredients[i].pop();
                }

                if ingredients[i].is_empty() {
                    if i == ingredients.len() - 1 {
                        let new_rec = recipes.pop().unwrap();
                        let _ = ingredients.pop();
                        res.push(new_rec.clone());
                        set.insert(new_rec);
                    } else {
                        let mut last_rec = recipes.pop().unwrap();
                        let mut last_ing = ingredients.pop().unwrap();

                        std::mem::swap(&mut ingredients[i], &mut last_ing);
                        std::mem::swap(&mut recipes[i], &mut last_rec);

                        res.push(last_rec.clone());
                        set.insert(last_rec);
                    }

                    has_update = true;
                } else {
                    i += 1;
                }
            }

            if !has_update { return res; }
        }
    }
}
