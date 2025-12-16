use std::io::Write;

mod laplace_expansion;
mod lu_decomposition;

fn main() {
    let mut inp: String = String::new();
    print!("Enter max size: ");
    let _ = std::io::stdout().flush();
    std::io::stdin()
        .read_line(&mut inp)
        .expect("Cannot read from stdin");
    let count: i32 = inp.trim().parse().expect("Couldn't parse String as i32");

    // laplace_expansion::bench_zeroes(count);
    let res = if lu_decomposition::test_zero(count) {
        "PASS"
    } else {
        "FAIL"
    };
    println!("Status: {}", res);
}

// fn generate_random_matrix(size: i32, max_value: f32) -> Vec<Vec<f32>> {
//     let mut matrix: Vec<Vec<f32>> = vec![];
//     for y in 0..size {
//         let mut row: Vec<f32> = vec![];
//         for x in 0..size {
//             row.push(0.0);
//         }
//         matrix.push(row);
//     }

//     matrix
// }
