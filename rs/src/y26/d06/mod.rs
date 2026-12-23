use util::*;

pub mod a;
pub mod b;

pub type IntType = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Light(IntType);
impl GraphCursor for Light {}

impl UnsafeFrom<&str> for Light {
    fn ufrom(s: &str) -> Self {
        Self(s.uinto())
    }
}

struct LightingGraph(UndirectedGraph<Light>);

impl FromStr for LightingGraph {
    type Err = E;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph = UndirectedGraph::new();
        for line in s.lines() {
            let (a, b) = line.ssplit_once('-');
            let a = a.uinto();
            b.split_parse::<Light>(',')
                .for_each(|b| graph.add_edge(a, b));
        }

        Ok(Self(graph))
    }
}

impl LightingGraph {
    pub fn find_corner_indices(&self) -> HashSet<usize> {
        self.0
            .edges
            .iter()
            .filter_map(|(k, v)| (v.len() == 2).then_some(*k))
            .collect::<HashSet<_>>()
    }

    fn find_middle(&self) -> Light {
        let mut visited = self.find_corner_indices();
        let mut search = visited
            .clone()
            .into_iter()
            .map(|idx| self.0.cursor(idx))
            .collect_vec();

        while search.len() > 1 {
            search = search
                .into_iter()
                .flat_map(|cursor| cursor.next())
                .filter(|cursor| visited.insert(cursor.index))
                .collect_vec();
        }
        *search[0].val()
    }
}

struct PositionMap(HashMap<usize, Position>);

impl PositionMap {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn insert(&mut self, cursor: Cursor<Light>, position: Position) {
        self.0.insert(cursor.index, position);
    }

    pub fn contains(&self, cursor: Cursor<Light>) -> bool {
        self.0.contains_key(&cursor.index)
    }
}

struct LightingGrid(HashMap<IntType, Position>);

impl From<LightingGraph> for LightingGrid {
    fn from(graph: LightingGraph) -> Self {
        let graph_cs = graph
            .0
            .cursor(*graph.find_corner_indices().iter().next().unwrap());
        let mut diagonal = Vec::from([(graph_cs, Position::new(0, 0))]);
        let mut coords = PositionMap::new();
        coords.insert(graph_cs, Position::new(0, 0));

        while coords.0.len() != graph.0.values.len() {
            // && diagonal.len() > 1 {
            // Start the next diagonal
            let mut new_diagonal = Vec::new();
            let (graph_cs, curr_pos) = diagonal[0];

            // Find guaranteed next diagonal pieces
            for (a, b) in diagonal.iter().tuple_windows() {
                let new_pos = Position::new(a.1.x, b.1.y);
                let b_indices = b.0.connected_indices().collect_vec();
                let new_cs =
                    a.0.next()
                        .find(|next_cs| {
                            !coords.contains(*next_cs) && b_indices.contains(&next_cs.index)
                        })
                        .unwrap();
                new_diagonal.push((new_cs, new_pos));
                coords.insert(new_cs, new_pos);
            }
            // Optional beginning diagonal
            for cs in diagonal[0].0.next() {
                if !coords.contains(cs) {
                    let new_pos = diagonal[0].1.next(Direction::D).unwrap();
                    new_diagonal.insert(0, (cs, new_pos));
                    coords.insert(cs, new_pos);
                    break;
                }
            }
            // Optional ending diagonal
            for cs in diagonal.last().unwrap().0.next() {
                if !coords.contains(cs) {
                    let new_pos = diagonal.last().unwrap().1.next(Direction::R).unwrap();
                    new_diagonal.push((cs, new_pos));
                    coords.insert(cs, new_pos);
                    break;
                }
            }
            diagonal = new_diagonal;
        }

        Self(
            coords
                .0
                .into_iter()
                .map(|(k, v)| (graph.0.cursor(k).val().0, v))
                .collect(),
        )
    }
}

fn run_find_coord(
    input: impl AsRef<str>,
    actual_1: Position,
    actual_2: Position,
    actual_3: Position,
    seeking_id: IntType,
) -> Result<Position, BoxError> {
    let mut grid: LightingGrid = input.as_ref().parse::<LightingGraph>()?.into();

    let pos = |id: IntType| *grid.0.get(&id).unwrap();

    let pos_1 = pos(1);
    let pos_2 = pos(2);
    let pos_3 = pos(3);
    let final_pos = pos(seeking_id);

    println!(
        "1: {:?}\n2: {:?}\n3: {:?}\n{}: {:?}",
        pos_1, pos_2, pos_3, seeking_id, final_pos
    );

    let pos_diff = pos_2.offset_from(pos_1);
    let pos_diff_3 = pos_3.offset_from(pos_1);
    let final_diff = final_pos.offset_from(pos_1);
    let actual_diff = actual_2.offset_from(actual_1);
    let actual_diff_3 = actual_3.offset_from(actual_1);

    for invert in [false, true] {
        for flip_x in [false, true] {
            for flip_y in [false, true] {
                let apply = |diff: PositionOffset| {
                    let diff = if invert { diff.transpose() } else { diff };
                    PositionOffset::new(
                        if flip_x { -diff.x } else { diff.x },
                        if flip_y { -diff.y } else { diff.y },
                    )
                };
                if apply(pos_diff) == actual_diff && apply(pos_diff_3) == actual_diff_3 {
                    return Ok(actual_1 + apply(final_diff));
                }
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d06/sample.txt").unwrap()).unwrap(), 6);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d06/input.txt").unwrap()).unwrap(), 987);
    }
}

#[cfg(test)]
mod test_b {
    use crate::y26::d06::run_find_coord;

    use super::b::run;
    use util::{read, Position};

    #[test]
    fn sample() {
        assert_eq!(
            run_find_coord(
                read("src/y26/d06/sample.txt").unwrap(),
                Position::new(11, 20),
                Position::new(10, 22),
                Position::new(12, 20),
                7
            )
            .unwrap(),
            Position::new(12, 22)
        );
    }

    #[test]
    fn offical() {
        assert_eq!(
            run_find_coord(
                read("src/y26/d06/input.txt").unwrap(),
                Position::new(47, 30),
                Position::new(29, 59),
                Position::new(56, 35),
                2026
            )
            .unwrap(),
            Position::new(31, 53)
        );
    }
}
