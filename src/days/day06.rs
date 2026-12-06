use petgraph::graph::{NodeIndex, UnGraph};
use regex::Regex;
use std::collections::{HashMap, VecDeque};
use std::num::NonZeroU32;
use std::{hint::black_box, sync::LazyLock};

use crate::{Part, time};

struct Day<'input> {
    // Replace with this puzzle's parsed data as needed.
    _input: &'input str,
    graph: UnGraph<u32, ()>,
}

impl<'input> Day<'input> {
    /// Reuse one graph node per input label, including destination-only labels.
    fn new(input: &'input str) -> Self {
        let mut graph = UnGraph::<u32, ()>::new_undirected();
        let mut nodes = HashMap::new();
        static NUMS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)").unwrap());
        for line in input.lines() {
            let mut nums = NUMS
                .find_iter(line)
                .map(|n| n.as_str().parse::<u32>().unwrap());
            if let Some(from) = nums.next() {
                let from_node = *nodes.entry(from).or_insert_with(|| graph.add_node(from));
                for num in nums {
                    let to_node = *nodes.entry(num).or_insert_with(|| graph.add_node(num));
                    graph.update_edge(from_node, to_node, ());
                }
            }
        }
        Self {
            _input: input,
            graph,
        }
    }

    /// Reconstruct a complete square grid; orientation is arbitrary.
    fn to_grid(&self) -> Vec<Vec<u32>> {
        let count = self.graph.node_count();
        if count == 0 {
            return Vec::new();
        }
        let side = count.isqrt();
        assert_eq!(side * side, count, "expected a square grid");
        if side == 1 {
            let node = self.graph.node_indices().next().unwrap();
            return vec![vec![self.graph[node]]];
        }

        let corner = self
            .graph
            .node_indices()
            .find(|&node| self.graph.neighbors(node).count() == 2)
            .expect("expected a grid corner");
        let left = self.distances(corner);
        let adjacent_corner = self
            .graph
            .node_indices()
            .find(|&node| self.graph.neighbors(node).count() == 2 && left[node.index()] == side - 1)
            .expect("expected an adjacent grid corner");
        let right = self.distances(adjacent_corner);

        let mut grid = vec![vec![0; side]; side];
        for node in self.graph.node_indices() {
            // Distances from top-left and top-right are x+y and (side-1-x)+y.
            let x = (left[node.index()] + side - 1 - right[node.index()]) / 2;
            let y = left[node.index()] - x;
            grid[y][x] = self.graph[node];
        }
        grid
    }

    fn distances(&self, start: NodeIndex) -> Vec<usize> {
        let mut distances = vec![usize::MAX; self.graph.node_count()];
        distances[start.index()] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            for neighbor in self.graph.neighbors(node) {
                if distances[neighbor.index()] == usize::MAX {
                    distances[neighbor.index()] = distances[node.index()] + 1;
                    queue.push_back(neighbor);
                }
            }
        }
        distances
    }

    fn middle(grid: &[Vec<u32>]) -> Option<u32> {
        let side = grid.len();
        if side.is_multiple_of(2) || grid.iter().any(|row| row.len() != side) {
            return None;
        }
        Some(grid[side / 2][side / 2])
    }

    fn part1(&self) -> Option<i64> {
        Self::middle(&self.to_grid()).map(i64::from)
    }

    fn coordinates(&self, target: u32, anchors: [(i64, i64); 3]) -> Option<(i64, i64)> {
        let grid = self.to_grid();
        let mut lights = [None; 3];
        let mut target_position = None;
        for (y, row) in grid.iter().enumerate() {
            for (x, &id) in row.iter().enumerate() {
                let position = (x as i64, y as i64);
                if (1..=3).contains(&id) {
                    lights[id as usize - 1] = Some(position);
                }
                if id == target {
                    target_position = Some(position);
                }
            }
        }
        let lights = [lights[0]?, lights[1]?, lights[2]?];
        let target = target_position?;
        for swap in [false, true] {
            for sx in [-1, 1] {
                for sy in [-1, 1] {
                    let orient = |(x, y)| {
                        if swap {
                            (sx * y, sy * x)
                        } else {
                            (sx * x, sy * y)
                        }
                    };
                    let first = orient(lights[0]);
                    let offset = (anchors[0].0 - first.0, anchors[0].1 - first.1);
                    if lights.iter().zip(anchors).all(|(&light, expected)| {
                        let (x, y) = orient(light);
                        (x + offset.0, y + offset.1) == expected
                    }) {
                        let (x, y) = orient(target);
                        return Some((x + offset.0, y + offset.1));
                    }
                }
            }
        }
        None
    }

    fn part2(&self) -> Option<String> {
        let (x, y) = self.coordinates(2026, [(47, 30), (29, 59), (56, 35)])?;
        Some(format!("{x},{y}"))
    }
}

pub fn run(input: &str, iterations: NonZeroU32) -> [Part; 2] {
    let day = Day::new(input);
    [
        time(iterations, || black_box(&day).part1()),
        time(iterations, || black_box(&day).part2()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_graph_from_labels() {
        let day = Day::new("7-8\n6-9,8\n7-9");
        let graph = &day.graph;
        assert_eq!(graph.node_count(), 4);
        assert_eq!(graph.edge_count(), 4);
        let nodes: HashMap<_, _> = graph
            .node_indices()
            .map(|index| (graph[index], index))
            .collect();
        for (from, to) in [(7, 8), (6, 9), (6, 8), (7, 9)] {
            assert!(graph.contains_edge(nodes[&from], nodes[&to]));
        }
    }

    #[test]
    fn reconstructs_grid_neighbors_and_preserves_labels() {
        for input in [EXAMPLE, "7-9,3\n9-7,42\n3-7,42\n42-9,3"] {
            let day = Day::new(input);
            let grid = day.to_grid();
            let side = day.graph.node_count().isqrt();
            assert_eq!(grid.len(), side);
            let mut labels: Vec<_> = grid.iter().flatten().copied().collect();
            labels.sort_unstable();
            let mut expected: Vec<_> = day.graph.node_weights().copied().collect();
            expected.sort_unstable();
            assert_eq!(labels, expected);
            let nodes: HashMap<_, _> = day
                .graph
                .node_indices()
                .map(|node| (day.graph[node], node))
                .collect();
            for y in 0..side {
                assert_eq!(grid[y].len(), side);
                for x in 0..side {
                    let node = nodes[&grid[y][x]];
                    if x + 1 < side {
                        assert!(day.graph.contains_edge(node, nodes[&grid[y][x + 1]]));
                    }
                    if y + 1 < side {
                        assert!(day.graph.contains_edge(node, nodes[&grid[y + 1][x]]));
                    }
                }
            }
        }
    }

    #[test]
    fn reconstructs_single_cell_grid() {
        assert_eq!(Day::new("42").to_grid(), vec![vec![42]]);
    }

    #[test]
    fn middle_requires_a_single_center_cell() {
        assert_eq!(Day::middle(&[vec![42]]), Some(42));
        assert_eq!(
            Day::middle(&[vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]]),
            Some(5)
        );
        assert_eq!(Day::middle(&[]), None);
        assert_eq!(Day::middle(&[vec![1, 2], vec![3, 4]]), None);
    }

    // Fill these in when the puzzle unlocks, then enable each test.
    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3;
";

    #[test]
    fn part1_example() {
        assert_eq!(Day::new(EXAMPLE).part1(), Some(6));
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            Day::new(EXAMPLE).coordinates(7, [(11, 20), (10, 22), (12, 20)]),
            Some((12, 22))
        );
    }

    #[test]
    fn coordinates_require_matching_anchors_and_an_existing_target() {
        let day = Day::new(EXAMPLE);
        assert_eq!(day.coordinates(7, [(0, 0), (0, 0), (0, 0)]), None);
        assert_eq!(day.coordinates(2026, [(11, 20), (10, 22), (12, 20)]), None);
    }
}
