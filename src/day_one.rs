use crate::utils::stream_inputs;
use crate::utils::rotation_to_step;

pub(crate) fn day_one(filename: &str) -> i32 {
    let mut dial: i32 = 50;
    let mut null_counter = 0;

    for rotation in stream_inputs(filename) {
        let step = rotation_to_step(&rotation);
        dial = (dial + step).rem_euclid(100);
        if dial == 0 {
            null_counter += 1;
        }
    }

    println!("Final dial position: {}", dial);
    println!("Password (number of times dial hit 0): {}", null_counter);

    null_counter
}

fn count_zero_clicks_bruteforce(prev_dial: i32, step: i32) -> i32 {
    // Boo, this is bad, but neither of formulas I came up with so far has worked
    let mut count = 0;
    let mut position = prev_dial;
    let sign = step.signum();
    let mut step_abs = step.abs();

    while step_abs > 0 {
        position = (position + sign).rem_euclid(100);
        if position == 0 {
            count += 1;
        }
        step_abs -= 1;
    }

    count
}


pub(crate) fn day_one_part_two(filename: &str) -> i32 {
    let mut dial: i32 = 50;
    let mut prev_dial: i32 = 50;
    let mut null_counter = 0;

    for rotation in stream_inputs(filename) {
        let step = rotation_to_step(&rotation);

        dial = (dial + step).rem_euclid(100);

        null_counter += count_zero_clicks_bruteforce(prev_dial, step);

        prev_dial = dial;
    }

    println!("Final dial position: {}", dial);
    println!("Password (number of times 0 was clicked): {}", null_counter);

    null_counter
}