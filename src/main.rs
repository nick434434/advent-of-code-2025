mod utils;
mod day_one;

fn main() {
    let day_one_result = day_one::day_one("input-1.txt");
    println!("Day One Result: {}", day_one_result);

    let day_one_part_two_result = day_one::day_one_part_two("input-1.txt");
    println!("Day One - Part Two Result: {}", day_one_part_two_result);
}
