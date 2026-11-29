use std::cmp::min;
use std::collections::VecDeque;
use std::io::stdin;

fn main() {
    let mut input = String::new();

    stdin().read_line(&mut input).unwrap();

    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());

    let (n, m) = (tokens.next().unwrap(), tokens.next().unwrap());

    input.clear();

    let mut graph: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n + 1];

    for _ in 0..m {
        stdin().read_line(&mut input).unwrap();

        let mut tokens = input
            .split_whitespace()
            .map(|s| s.parse::<usize>().unwrap());

        let (a, b, c) = (
            tokens.next().unwrap(),
            tokens.next().unwrap(),
            tokens.next().unwrap(),
        );

        input.clear();

        graph[a].push((b, c));
        graph[b].push((a, c));
    }

    stdin().read_line(&mut input).unwrap();

    let mut tokens = input
        .split_whitespace()
        .map(|s| s.parse::<usize>().unwrap());

    let (start, end) = (tokens.next().unwrap(), tokens.next().unwrap());

    input.clear();

    let mut need_visit: VecDeque<(usize, usize)> = VecDeque::with_capacity(m);
    let mut distances = vec![0; n + 1];

    need_visit.push_back((start, 1_000_000_000));

    while !need_visit.is_empty() {
        let (cur_node, cur_weight) = need_visit.pop_front().unwrap();

        if distances[cur_node] > cur_weight {
            continue;
        }

        for (next_node, weight) in &graph[cur_node] {
            let next_weight = min(cur_weight, *weight);

            let distance_value = distances[*next_node];

            if next_weight > distance_value {
                distances[*next_node] = next_weight;

                need_visit.push_back((*next_node, next_weight));
            }
        }
    }

    println!("{}", distances[end]);
}
