fn initialize_matrix(size: usize, unit: bool) -> Vec<Vec<f32>> {
    let mut matrix: Vec<Vec<f32>> = vec![];
    for y in 0..size {
        let mut row: Vec<f32> = vec![];
        for x in 0..size {
            if unit && x == y {
                row.push(1.0);
                continue;
            }
            row.push(0.0);
        }
        matrix.push(row);
    }

    matrix
}

fn print_matrix(matrix: &Vec<Vec<f32>>) {
    let size: usize = matrix.len();

    for y in 0..size {
        let mut row_str: String = String::new();
        for x in 0..size {
            let _value: f32 = matrix[y][x];
            row_str += stringify!(_value);
            row_str += "\t";
        }
        println!("{}", row_str);
    }
}

pub fn determinant(matrix: Vec<Vec<f32>>, debug: bool) -> f32 {
    let size: usize = matrix.len();

    let mut upper_matrix = initialize_matrix(size, false);
    let mut lower_matrix = initialize_matrix(size, true);

    for ay in 0..size {
        for ax in 0..size {
            let mut value: f32 = matrix[ay][ax];

            if ay > ax {
                // Populate Lower Matrix
                for i in 0..(std::cmp::min(ay, ax) + 1) {
                    if i == std::cmp::min(ay, ax) {
                        if upper_matrix[ax][i] == 0.0 {
                            continue;
                        }
                        value /= upper_matrix[ax][i];
                    } else {
                        value -= lower_matrix[ay][i] * upper_matrix[i][ax];
                    }
                }
                lower_matrix[ay][ax] = value;
            } else {
                // Populate Upper Matrix
                for i in 0..(std::cmp::min(ay, ax) + 1) {
                    if i == std::cmp::min(ay, ax) {
                        value /= lower_matrix[ay][i];
                    } else {
                        value -= lower_matrix[ay][i] * upper_matrix[i][ax];
                    }
                }
                upper_matrix[ay][ax] = value;
            }
        }
    }

    if debug {
        println!("Upper Matrix: ");
        print_matrix(&upper_matrix);
        println!("Lower Matrix: ");
        print_matrix(&lower_matrix);
    }

    let mut det: f32 = 1.0;
    for idx in 0..size {
        det *= upper_matrix[idx][idx];
    }
    det.round()
}

pub fn test_zero(size: i32) -> bool {
    let mut count: f32 = 1.0;
    let mut matrix: Vec<Vec<f32>> = vec![];
    for _ in 0..size {
        let mut row: Vec<f32> = vec![];
        for _ in 0..size {
            row.push(count);
            count += 1.0;
        }
        matrix.push(row);
    }

    // Benchmark
    let before = std::time::Instant::now();
    let det: f32 = determinant(matrix, false);
    println!("{}x{} matrix: {:.2?}", size, size, before.elapsed());

    if size == 2 {
        return det == -2.0;
    }
    det == 0.0
}
