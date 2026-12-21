
use std::io::{self, Read};

fn main() {
    // Read the complete input
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    // Convert input into an iterator of tokens
    let mut iter = input.split_whitespace();

    // Read number of test cases
    let t: usize = iter.next().unwrap().parse().unwrap();

    // Process every test case
    for _ in 0..t {
        // Read number of models
        let n: usize = iter.next().unwrap().parse().unwrap();

        // Store model name and its score interval
        let mut models: Vec<(String, i64, i64)> = Vec::new();

        // Store all minimum possible scores
        let mut left: Vec<i64> = Vec::new();

        // Store all maximum possible scores
        let mut right: Vec<i64> = Vec::new();

        // Read every model
        for _ in 0..n {
            // Read model name
            let name = iter.next().unwrap().to_string();

            // Read estimated score
            let estimate: i64 = iter.next().unwrap().parse().unwrap();

            // Read score error
            let error: i64 = iter.next().unwrap().parse().unwrap();

            // Calculate minimum possible score
            let l = estimate - error;

            // Calculate maximum possible score
            let r = estimate + error;

            // Save model information
            models.push((name, l, r));

            // Save minimum score
            left.push(l);

            // Save maximum score
            right.push(r);
        }

        // Sort minimum scores
        left.sort_unstable();

        // Sort maximum scores
        right.sort_unstable();

        // Sort models by name (ASCII lexicographical order)
        models.sort_by(|a, b| a.0.cmp(&b.0));

        // Calculate ranking for every model
        for (name, l, r) in models {

            // Find first minimum score strictly greater than r
            let pos_best = left.partition_point(|&x| x <= r);

            // Count models that must score strictly higher
            let best = 1 + n - pos_best;

            // Find first maximum score strictly greater than l
            let pos_worst = right.partition_point(|&x| x <= l);

            // Check whether the model itself would be counted
            let self_count = if r > l { 1 } else { 0 };

            // Calculate worst possible ranking
            let worst = 1 + n - pos_worst - self_count;

            // Print model name and ranking interval
            println!("{} {} {}", name, best, worst);
        }
    }
}
