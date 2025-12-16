fn trim_matrix(matrix: &Vec<Vec<i32>>, skip_x: usize, skip_y: usize) -> Vec<Vec<i32>> {
    let length: usize = matrix.len();
    let mut new_vec: Vec<Vec<i32>> = vec![];

    for y in 0..length {
        if y == skip_y {
            continue;
        }

        let mut row: Vec<i32> = vec![];
        for x in 0..length {
            if x == skip_x {
                continue;
            }
            row.push(matrix[y][x]);
        }
        new_vec.push(row);
    }

    new_vec
}

pub fn determinant(matrix: &Vec<Vec<i32>>) -> i32 {
    if matrix.len() == 2 {
        matrix[0][0] * matrix[1][1] - matrix[1][0] * matrix[0][1]
    } else {
        let mut det: i32 = 0;

        for y in 0..matrix.len() {
            let cell: i32 = matrix[y][0];
            let trimmed_matrix: Vec<Vec<i32>> = trim_matrix(matrix, 0, y);
            let sign = if y % 2 == 0 { 1 } else { -1 };
            det += sign * cell * determinant(&trimmed_matrix);
        }

        det
    }
}

pub fn test_zero(size: i32) -> bool {
    let mut count: i32 = 1;
    let mut matrix: Vec<Vec<i32>> = vec![];
    for _ in 0..size {
        let mut row: Vec<i32> = vec![];
        for _ in 0..size {
            row.push(count);
            count += 1;
        }
        matrix.push(row);
    }

    // Benchmark
    let before = std::time::Instant::now();
    let det: i32 = determinant(&matrix);
    println!("{}x{} matrix: {:.2?}", size, size, before.elapsed());

    if size == 2 {
        return det == -2;
    }
    det == 0
}

pub fn bench_zeroes(max_size: i32) {
    for size in 2..(max_size + 1) {
        let res: bool = test_zero(size);
        println!(
            "{}x{} matrix: {}",
            size,
            size,
            if res { "PASS" } else { "FAIL" }
        );
        println!("\n");
    }
}
