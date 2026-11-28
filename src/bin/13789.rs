fn main() {
    let mut input = String::new();

    std::io::stdin().read_line(&mut input).unwrap();

    let n: i32 = input.trim().parse().unwrap();

    input.clear();

    std::io::stdin().read_line(&mut input).unwrap();

    let mut line: Vec<i32> = input
        .split_whitespace()
        .rev()
        .map(|value| value.parse().unwrap())
        .collect();

    let mut stack: Vec<i32> = Vec::with_capacity(line.len());

    let mut cur_num = 1;

    let mut flag = true;

    while cur_num < n {
        if line.is_empty() {
            if *stack.last().unwrap_or(&-1) == cur_num {
                stack.pop();
                cur_num += 1;
            } else {
                flag = false;
                break;
            }
        } else if *line.last().unwrap() == cur_num {
            line.pop();
            cur_num += 1;
        } else if *stack.last().unwrap_or(&-1) == cur_num {
            stack.pop();
            cur_num += 1;
        } else {
            stack.push(line.pop().unwrap());
        }
    }

    println!("{}", if flag { "Nice" } else { "Sad" });
}
