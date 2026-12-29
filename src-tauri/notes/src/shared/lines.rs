//! A test plan that was changed in two places at once. Both had the same one before, so what only one of them changed is
//! known, line by line.

/// Two plans with more different lines than this aren't compared. They have little in common.
const MOST: usize = 2_000;

/// Both changes in one text. Where both changed the same line, it's as it is here: this one comes last.
pub(super) fn merged(before: &str, here: &str, there: &str) -> String {
    let [before, here, there] = [before, here, there].map(|text| text.split_inclusive('\n').collect::<Vec<_>>());
    let (in_here, in_there) = (same_lines(&before, &here), same_lines(&before, &there));
    let mut text = String::new();
    let (mut b, mut h, mut t) = (0, 0, 0);
    // Up to each line that's in all three, and then to the end.
    let in_all = (0..before.len()).filter_map(|at| Some((at, in_here[at]?, in_there[at]?)));
    for (to_b, to_h, to_t) in in_all.chain([(before.len(), here.len(), there.len())]) {
        text.extend(either(&before[b..to_b], &here[h..to_h], &there[t..to_t]));
        text.extend(before.get(to_b).copied());
        (b, h, t) = (to_b + 1, to_h + 1, to_t + 1);
    }
    text
}

fn either<'a>(before: &[&'a str], here: &[&'a str], there: &[&'a str]) -> Vec<&'a str> {
    if here == before {
        there.to_vec()
    } else if there == before || here.len() != before.len() || there.len() != before.len() {
        here.to_vec()
    } else {
        // Lines next to each other, of which each side changed some.
        let lines = before.iter().zip(here).zip(there);
        lines.map(|((before, here), there)| if here == before { *there } else { *here }).collect()
    }
}

/// Where each line of `before` is in `now`, for as many as can be the same in the same order.
fn same_lines(before: &[&str], now: &[&str]) -> Vec<Option<usize>> {
    let mut same = vec![None; before.len()];
    let start = before.iter().zip(now).take_while(|(one, other)| one == other).count();
    let end =
        before[start..].iter().rev().zip(now[start..].iter().rev()).take_while(|(one, other)| one == other).count();
    for (at, same) in same.iter_mut().enumerate().take(start) {
        *same = Some(at);
    }
    for at in 1..=end {
        same[before.len() - at] = Some(now.len() - at);
    }
    let (one, other) = (&before[start..before.len() - end], &now[start..now.len() - end]);
    if one.len() > MOST || other.len() > MOST {
        return same;
    }
    // How many can be the same from here on.
    let mut most = vec![vec![0_u16; other.len() + 1]; one.len() + 1];
    for a in (0..one.len()).rev() {
        for b in (0..other.len()).rev() {
            let one_more = most[a + 1][b + 1] + 1;
            most[a][b] = if one[a] == other[b] { one_more } else { most[a + 1][b].max(most[a][b + 1]) };
        }
    }
    let (mut a, mut b) = (0, 0);
    while a < one.len() && b < other.len() {
        if one[a] == other[b] {
            same[start + a] = Some(start + b);
            (a, b) = (a + 1, b + 1);
        } else if most[a + 1][b] >= most[a][b + 1] {
            a += 1;
        } else {
            b += 1;
        }
    }
    same
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "# Lamps\n\n- [ ] One\n- [ ] Two\n- [ ] Three\n";

    #[test]
    fn a_change_on_each_side_stays() {
        let here = PLAN.replace("Two", "Two, at night");
        let there = PLAN.replace("# Lamps", "# The lamps") + "- [ ] Four\n";
        let both = "# The lamps\n\n- [ ] One\n- [ ] Two, at night\n- [ ] Three\n- [ ] Four\n";
        assert_eq!(merged(PLAN, &here, &there), both);
        assert_eq!(merged(PLAN, &there, &here), both);
    }

    #[test]
    fn lines_next_to_each_other_can_change_on_both_sides() {
        let (here, there) = (PLAN.replace("One", "1"), PLAN.replace("Two", "2"));
        assert_eq!(merged(PLAN, &here, &there), "# Lamps\n\n- [ ] 1\n- [ ] 2\n- [ ] Three\n");
    }

    #[test]
    fn the_same_line_is_as_it_is_here() {
        let (here, there) = (PLAN.replace("Two", "Here"), PLAN.replace("Two", "There").replace("Three", "3"));
        assert_eq!(merged(PLAN, &here, &there), "# Lamps\n\n- [ ] One\n- [ ] Here\n- [ ] 3\n");
    }

    #[test]
    fn a_line_can_go_on_one_side() {
        let there = PLAN.replace("- [ ] One\n", "");
        let here = PLAN.replace("Three", "3");
        assert_eq!(merged(PLAN, &here, &there), "# Lamps\n\n- [ ] Two\n- [ ] 3\n");
        assert_eq!(merged(PLAN, PLAN, &there), there);
        assert_eq!(merged(PLAN, &here, PLAN), here);
        assert_eq!(merged("", "a\n", "b"), "a\n");
        assert_eq!(merged("a", "a", ""), "");
    }
}
