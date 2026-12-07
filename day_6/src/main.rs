use std::collections::HashSet;
use std::collections::VecDeque;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Instant;
use std::{clone, fs, option, result};

#[derive(Debug, Clone)]
struct Graph {
    nodes: HashMap<i32, BTreeSet<i32>>,
}

// Vec<(Position, Vec<(i32, Position)>)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TraversalResult {
    sum: Position,
    choices: Vec<(i32, Position)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn distance(&self, other: Position) -> i32 {
        (other.x - self.x).abs() + (other.y - self.y).abs()
    }
}

//copied from somehwere

fn bfs_path(graph: &HashMap<i32, BTreeSet<i32>>, start: i32, to: i32) -> Option<Vec<i32>> {
    if start == to {
        return Some(vec![start]);
    }

    let mut visited = BTreeSet::new();
    let mut parent: HashMap<i32, i32> = HashMap::new();
    let mut queue = VecDeque::new();

    visited.insert(start);
    queue.push_back(start);

    while let Some(node) = queue.pop_front() {
        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if visited.insert(neighbor) {
                    parent.insert(neighbor, node);
                    if neighbor == to {
                        // reconstruct
                        let mut path = vec![to];
                        let mut cur = to;
                        while let Some(&p) = parent.get(&cur) {
                            path.push(p);
                            cur = p;
                        }
                        path.reverse();
                        return Some(path);
                    }
                    queue.push_back(neighbor);
                }
            }
        }
    }
    None
}

impl Graph {
    fn parse(input: &str) -> Self {
        let mut nodes = HashMap::new();

        for line in input.lines() {
            let first_split = line.split("-").collect::<Vec<&str>>();
            let vertex: i32 = first_split.get(0).unwrap().parse().unwrap();

            let nums = first_split.get(1).unwrap();
            for num_str in nums.split(",") {
                let other_vertex: i32 = num_str.parse().unwrap();
                nodes
                    .entry(vertex)
                    .or_insert(BTreeSet::new())
                    .insert(other_vertex);
                nodes
                    .entry(other_vertex)
                    .or_insert(BTreeSet::new())
                    .insert(vertex);
            }
        }

        Self { nodes }
    }

    fn find_center(&self) -> HashMap<i32, BTreeSet<i32>> {
        let mut n = self.nodes.clone();
        while n.len() > 1 {
            let removables: BTreeSet<_> = n
                .iter()
                .filter(|(_, edges)| edges.len() <= 3)
                .map(|(vertex, _)| vertex.clone())
                .collect();
            n.retain(|k, _| !removables.contains(k));

            n.iter_mut().for_each(|(_, edges)| {
                removables.iter().for_each(|v_remove| {
                    edges.remove(v_remove);
                });
            });
        }
        n
    }

    fn find_points(&self) -> HashMap<i32, BTreeSet<i32>> {
        let points = [1, 2, 3];
        let mut n = self.nodes.clone();
        let mut layer = 0;
        while n.len() > 1 {
            let removables: BTreeSet<_> = n
                .iter()
                .filter(|(_, edges)| edges.len() <= 3)
                .map(|(vertex, _)| vertex.clone())
                .collect();

            for k in removables.clone() {
                if points.contains(&k) {
                    println!("yo, we got {k} in layer {layer}");
                }
            }
            n.retain(|k, _| !removables.contains(k));

            n.iter_mut().for_each(|(_, edges)| {
                removables.iter().for_each(|v_remove| {
                    edges.remove(v_remove);
                });
            });
            layer += 1;
        }
        println!("total layers {layer}");
        n
    }

    fn find_path(&self, from: i32, to: i32) {
        let graph_clone = self.nodes.clone();
        println!("{:?}", bfs_path(&graph_clone, from, to));
    }

    fn find_position(&self, id: i32) {
        let id1 = Position { x: 47, y: 30 };
        let id2 = Position { x: 29, y: 59 };
        let id3 = Position { x: 56, y: 35 };
        let id2026 = Position { x: 0, y: 0 };
        let ids = vec![id1, id2, id3];

        let mut known: HashMap<i32, Position> = HashMap::new();
        known.insert(1, id1);
        known.insert(2, id2);
        known.insert(3, id3);

        let path1to2 = bfs_path(&self.nodes.clone(), 1, 2).unwrap();
        let path1to2mag = path1to2.len() - 1;
        let path1to3 = bfs_path(&self.nodes.clone(), 1, 3).unwrap();
        let path1to3mag = path1to3.len() - 1;

        let path1to2026 = bfs_path(&self.nodes.clone(), 1, 2026).unwrap();
        let path2to2026 = bfs_path(&self.nodes.clone(), 2, 2026).unwrap();
        let path3to2026 = bfs_path(&self.nodes.clone(), 3, 2026).unwrap();

        println!("path1to2026: {:?}", path1to2026);

        println!("path1: {:?}", path1to2);
        println!("path1mag : {path1to2mag}");
        println!("distance point 1 and 2 = {}", id1.distance(id2));
        println!("path2: {:?}", path1to3);
        println!("path1mag : {path1to3mag}");
        println!("distance point 1 and 3 = {}", id1.distance(id3));

        let id1_ = Position { x: 0, y: 0 };
        let id2_ = Position {
            x: id2.x - id1.x,
            y: id2.y - id1.y,
        };
        let id3_ = Position {
            x: id3.x - id1.x,
            y: id3.y - id1.y,
        };

        println!("{id1_:?}");
        println!("{id2_:?}");
        println!("{id3_:?}");

        //println!("p1 to p2 manhattan distance {}", id1.distance(id2));
        //println!("p1 to p3 manhattan distance {}", id1.distance(id3));
        println!("p1 ({},{})", id1.x, id1.y);
        println!("p2 ({},{})", id2.x, id2.y);
        println!("p3 ({},{})", id3.x, id3.y);

        println!("p1 to p2026 manhattan distance {}", path1to2026.len());
        println!("p2 to p2026 manhattan distance {}", path2to2026.len());
        println!("p3 to p2026 manhattan distance {}", path3to2026.len());

        let corners: Vec<i32> = self
            .nodes
            .clone()
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2)
            .map(|(k, _)| k.clone())
            .collect();

        corners.iter().for_each(|corner| {
            println!(
                "p1 to corner {corner} manhattan {}",
                bfs_path(&self.nodes.clone(), 1, *corner).unwrap().len()
            );
            println!(
                "p2 to corner {corner} manhattan {}",
                bfs_path(&self.nodes.clone(), 2, *corner).unwrap().len()
            );
            println!(
                "p3 to corner {corner} manhattan {}",
                bfs_path(&self.nodes.clone(), 3, *corner).unwrap().len()
            );
            for c in &corners {
                if c == corner {
                    continue;
                }
                println!(
                    "corner {corner} to corner {c} manhattan {}",
                    bfs_path(&self.nodes.clone(), *c, *corner).unwrap().len()
                );
            }
            println!();
        });

        // (x - x1).abs() + (y - y1).abs() = 12
        // (x - x2).abs() + (y - y2).abs() = 37
        // (x - x3).abs() + (y - y3).abs() = 16

        //println!("p1 to p2026 manhattan distance {}", id1_.distance(id3_));

        self.find_points();

        let possibilities = [
            [
                Position::new(1, 0),
                Position::new(0, 1),
                Position::new(-1, 0),
                Position::new(0, -1),
            ],
            [
                Position::new(1, 0),
                Position::new(0, -1),
                Position::new(-1, 0),
                Position::new(0, 1),
            ],
        ];
        for orientation in possibilities {
            for shift in (0..4) {
                let mut value2026 = Position::new(0, 0);

                let starter_corner = corners.get(0).unwrap();
                //print!("start! {starter_corner} -> ");

                let mut current_vertex = *self.nodes.get(starter_corner).unwrap().first().unwrap();
                //print!("{current_vertex} -> ");
                let mut visited: Vec<i32> = Vec::new();

                visited.push(*starter_corner);
                visited.push(current_vertex);

                let mut direction = 0; // 0 1 2 3
                let mut consumable_map: HashMap<i32, BTreeSet<i32>> = self.nodes.clone();
                let mut checkpoint_found = false;
                let checkpoints = [1, 2, 3];
                let thepositions = vec![id1, id2, id3];
                let mut position_tracker = Position { x: 0, y: 0 };
                loop {
                    let (changed_direction, next_vertex) =
                        self.get_next_vertex(&current_vertex, &visited, &mut consumable_map);

                    let prev = visited[visited.len() - 2];
                    let turned = self.nodes[&prev]
                        .intersection(&self.nodes[&next_vertex])
                        .count()
                        == 2;

                    if changed_direction || turned {
                        direction = (direction + 1) % 4
                    }

                    if checkpoint_found {
                        position_tracker.x += orientation[(direction + shift) % 4].x;
                        position_tracker.y += orientation[(direction + shift) % 4].y;
                        if next_vertex == 2026 {
                            value2026 = position_tracker.clone();
                        }
                    }

                    if checkpoints.contains(&next_vertex) && checkpoint_found {
                        let to_check = thepositions.get(next_vertex as usize - 1).unwrap().clone();
                        if to_check.x != position_tracker.x || to_check.y != position_tracker.y {
                            /*println!(
                                "FAIL! should be({},{}) but is({},{}), the vertex{}",
                                to_check.x,
                                to_check.y,
                                position_tracker.x,
                                position_tracker.y,
                                next_vertex
                            );*/
                            break;
                        } else {
                            println!(
                                "SUCCESS! should be({},{}) and is({},{}), the vertex{}",
                                to_check.x,
                                to_check.y,
                                position_tracker.x,
                                position_tracker.y,
                                next_vertex
                            );
                        }
                    }

                    if checkpoints.contains(&next_vertex) && !checkpoint_found {
                        //println!("checkpoint found {next_vertex}");
                        //println!("pull out from {}", next_vertex as usize - 1);

                        checkpoint_found = true;
                        position_tracker =
                            thepositions.get(next_vertex as usize - 1).unwrap().clone();
                    }

                    visited.push(next_vertex);
                    /*
                    match direction {
                        0 => print!("{next_vertex} ^-> "),
                        1 => print!("{next_vertex} >-> "),
                        2 => print!("{next_vertex} v-> "),
                        3 => print!("{next_vertex} <-> "),
                        _ => print!("?"),
                    }*/

                    if visited.len() == self.nodes.len() {
                        println!(
                            "WOA!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!! {:?}",
                            value2026
                        );
                        break;
                    }
                    current_vertex = next_vertex;
                }
            }
        }
    }

    fn get_next_vertex(
        &self,
        current_vertex: &i32,
        visited: &[i32],
        consumable_map: &mut HashMap<i32, BTreeSet<i32>>,
    ) -> (bool, i32) {
        let neighbors = consumable_map.get(current_vertex).unwrap().clone();

        let edge_neighbors: Vec<&i32> = neighbors
            .iter()
            .filter(|neigh| consumable_map.get(neigh).map_or(false, |s| s.len() <= 3))
            .collect();

        let all_visited = edge_neighbors.iter().all(|neigh| visited.contains(neigh));
        if all_visited {
            let inner_neighbor = neighbors
                .iter()
                .filter(|neigh| consumable_map.get(neigh).map_or(false, |s| s.len() > 3))
                .next()
                .expect("no inner neighbor with degree > 3");

            let removables: HashSet<i32> = consumable_map
                .iter()
                .filter(|(_, edges)| edges.len() <= 3)
                .map(|(k, _)| *k)
                .collect();

            consumable_map.retain(|k, _| !removables.contains(k));

            consumable_map.values_mut().for_each(|edges| {
                edges.retain(|e| !removables.contains(e));
            });

            return (true, *inner_neighbor);
        }

        let prev = visited[visited.len() - 2];
        let next_vertex = edge_neighbors
            .iter()
            .filter(|n| !visited.contains(**n))
            .min_by_key(|n| self.nodes[&prev].intersection(&self.nodes[**n]).count())
            .expect("no unvisited edge neighbor");

        (false, **next_vertex)
    }
}
/*fn traverse_all(
    path: &[i32],
    index: usize,
    constraints: &HashMap<i32, Vec<Position>>,
    sum: &Position,
    current: &mut Vec<(i32, Position)>,
    out: &mut Vec<TraversalResult>,
) {
    if index == path.len() {
        //println!("current: {current:?} and sum: {sum:?}");
        return out.push(TraversalResult {
            sum: sum.clone(),
            choices: current.clone(),
        });
    }

    match constraints.get(&path[index]) {
        Some(options) => {
            for opt in options {
                let new_sum = Position {
                    x: sum.x + opt.x,
                    y: sum.y + opt.y,
                };
                current.push((path[index], *opt));
                traverse_all(path, index + 1, constraints, &new_sum, current, out);
                current.pop();
            }
        }
        None => {
            println!("checkpoint!!!!!!!!");
            traverse_all(path, index + 1, constraints, sum, current, out);
        }
    }
}*/
fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let start: Instant = Instant::now();
    let graph = Graph::parse(&input);
    //println!("{:?}", graph.nodes);

    //println!("{:?}", graph.find_center());
    let p1_elapsed = start.elapsed();
    let start: Instant = Instant::now();
    let p2_elapsed = start.elapsed();

    println!("p1 took: {:?}", p1_elapsed);
    //println!("p2 took: {:?}", p2_elapsed);

    //println!("total:  {:?}", p1_elapsed + p2_elapsed);
    //
    graph.find_position(7);
    //
}
