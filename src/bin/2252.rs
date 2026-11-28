use std::collections::HashSet;
use std::fmt::Write;

#[derive(Debug)]
struct Student {
    pub pre: HashSet<usize>,
    pub post: HashSet<usize>,
}

impl Student {
    fn new() -> Self {
        Self {
            pre: HashSet::new(),
            post: HashSet::new(),
        }
    }
}

fn main() {
    let mut input = String::new();
    let mut output = String::new();

    std::io::stdin().read_line(&mut input).unwrap();

    let mut tokens = input.split_whitespace();

    let (n, m): (usize, usize) = (
        tokens.next().unwrap().parse().unwrap(),
        tokens.next().unwrap().parse().unwrap(),
    );

    let mut students: Vec<Student> = (0..=n).map(|_| Student::new()).collect();

    let mut can_start: Vec<bool> = vec![true; n + 1];

    input.clear();

    for _ in 0..m {
        std::io::stdin().read_line(&mut input).unwrap();

        let mut tokens = input.split_whitespace();

        let (a, b): (usize, usize) = (
            tokens.next().unwrap().parse().unwrap(),
            tokens.next().unwrap().parse().unwrap(),
        );

        input.clear();

        students[b].pre.insert(a);
        students[a].post.insert(b);

        can_start[b] = false;
    }

    let mut start_vector: Vec<usize> = can_start
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, &value)| value.then_some(index))
        .collect();

    while !start_vector.is_empty() {
        let cur = start_vector.pop().unwrap();

        write!(output, "{} ", cur).unwrap();

        let cnt = &students[cur].post.clone();

        for post_num in cnt {
            students[*post_num].pre.remove(&cur);

            if students[*post_num].pre.is_empty() {
                start_vector.push(*post_num);
            }
        }
    }

    print!("{}", output);
}
