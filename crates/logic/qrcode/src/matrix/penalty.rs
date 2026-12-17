//! The four penalty rules that choose the mask.

/// The 1:1:3:1:1 finder shape, with four light modules after it or before it.
const FINDER_LIKE: [[bool; 11]; 2] = [
    [
        true, false, true, true, true, false, true, false, false, false, false,
    ],
    [
        false, false, false, false, true, false, true, true, true, false, true,
    ],
];

/// The penalty of a `size` by `size` symbol. Lower is better.
pub(super) fn score(modules: &[bool], size: usize) -> usize {
    let lines = lines(modules, size);
    long_runs(&lines) + square_blocks(modules, size) + finder_likes(&lines) + imbalance(modules)
}

/// Every row, then every column.
fn lines(modules: &[bool], size: usize) -> Vec<Vec<bool>> {
    let rows = modules.chunks(size).map(<[bool]>::to_vec);
    let columns = (0..size).map(|col| modules.iter().skip(col).step_by(size).copied().collect());
    rows.chain(columns).collect()
}

/// Rule 1: a run of five or more of one color costs its length less 2.
fn long_runs(lines: &[Vec<bool>]) -> usize {
    lines
        .iter()
        .flat_map(|line| line.chunk_by(|a, b| a == b))
        .filter(|run| run.len() >= 5)
        .map(|run| run.len() - 2)
        .sum()
}

/// Rule 2: each 2x2 block of one color costs 3.
fn square_blocks(modules: &[bool], size: usize) -> usize {
    (0..size - 1)
        .flat_map(|row| (0..size - 1).map(move |col| row * size + col))
        .filter(|&corner| {
            [corner + 1, corner + size, corner + size + 1]
                .iter()
                .all(|&other| modules[other] == modules[corner])
        })
        .count()
        * 3
}

/// Rule 3: each finder-like stretch of a line costs 40.
fn finder_likes(lines: &[Vec<bool>]) -> usize {
    lines
        .iter()
        .flat_map(|line| line.windows(11))
        .filter(|&window| FINDER_LIKE.iter().any(|pattern| window == pattern))
        .count()
        * 40
}

/// Rule 4: 10 for each whole 5% that the dark share is away from half,
/// counted from whichever multiple of 5% around it is nearer to half.
fn imbalance(modules: &[bool]) -> usize {
    let dark = modules.iter().filter(|&&dark| dark).count();
    let fives = dark * 100 / modules.len() / 5;
    fives.abs_diff(10).min((fives + 1).abs_diff(10)) * 10
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `#` is dark.
    fn modules(drawing: &str) -> Vec<bool> {
        drawing.chars().map(|module| module == '#').collect()
    }

    #[test]
    fn lines_are_the_rows_then_the_columns() {
        assert_eq!(
            lines(&modules("##.."), 2),
            [modules("##"), modules(".."), modules("#."), modules("#."),]
        );
    }

    #[test]
    fn a_run_costs_from_five_modules() {
        let cost = |line| long_runs(&[modules(line)]);
        assert_eq!(cost("####"), 0);
        assert_eq!(cost("#####"), 3);
        assert_eq!(cost("......."), 5);
        assert_eq!(cost("#####......"), 3 + 4);
        assert_eq!(cost("####.####"), 0);
    }

    #[test]
    fn each_square_of_one_color_costs_3() {
        assert_eq!(square_blocks(&modules("#########"), 3), 4 * 3);
        assert_eq!(square_blocks(&modules("........."), 3), 4 * 3);
        assert_eq!(square_blocks(&modules("#.#.#.#.#"), 3), 0);
        assert_eq!(square_blocks(&modules("##.##...#"), 3), 3);
        // One module of the four differs, in each place.
        for odd in [".###", "#.##", "##.#", "###."] {
            assert_eq!(square_blocks(&modules(odd), 2), 0, "{odd}");
        }
    }

    #[test]
    fn each_finder_shape_costs_40() {
        let cost = |line| finder_likes(&[modules(line)]);
        assert_eq!(cost("#.###.#...."), 40);
        assert_eq!(cost("....#.###.#"), 40);
        assert_eq!(cost("....#.###.#...."), 2 * 40);
        assert_eq!(cost("#.###.#..."), 0);
        assert_eq!(cost("#.###.#...#"), 0);
    }

    #[test]
    fn imbalance_costs_10_for_each_5_percent_from_half() {
        let cost = |dark: usize| {
            let symbol: Vec<bool> = (0..100).map(|i| i < dark).collect();
            imbalance(&symbol)
        };
        for (dark, expected) in [
            (0, 90),
            (39, 20),
            (40, 10),
            (44, 10),
            (45, 0),
            (50, 0),
            (54, 0),
            (55, 10),
            (60, 20),
            (100, 100),
        ] {
            assert_eq!(cost(dark), expected, "{dark}% dark");
        }
        // The share, not the count: 3 of 4 is 75%.
        assert_eq!(imbalance(&modules("###.")), 50);
    }

    #[test]
    fn the_score_adds_the_four_rules() {
        // All dark, 11 by 11: 22 runs of 11, 100 squares, no finder shape.
        assert_eq!(score(&[true; 121], 11), 22 * 9 + 100 * 3 + 100);
        // One finder-shaped row among light ones.
        let mut symbol = modules("#.###.#....");
        symbol.resize(121, false);
        let lines = lines(&symbol, 11);
        assert_eq!(finder_likes(&lines), 40);
        assert_eq!(
            score(&symbol, 11),
            long_runs(&lines) + square_blocks(&symbol, 11) + 40 + imbalance(&symbol)
        );
    }
}
