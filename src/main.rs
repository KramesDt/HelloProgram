fn main() {
    println!("Compilation in progress! ... and Done!");
    // let x: i32 = -45;
    // let y:u32 = 324;
    // println!("The value of x is: {}", x);
    // println!("The value of y is: {}", y);
    let numners:[i32; 5] = [1, 2, 3, 4, 5];
    println!("The value of numners is: {:?}", numners);

    let fruits: [&str; 4] = ["Apple", "Banana", "Mango", "Orange"];
    println!("The value of fruits is: {:?}", fruits);
    println!("The value of fruits[2] is: {}", fruits[2]);

    let number_slice: &[i32] = &[1, 2, 3, 4];
    println!("The value of numberSlice is: {:?}", number_slice);

    let book_slice: &[&String] = &[&"IT".to_string(), &"Harry Potter".to_string(), &"The Alchemist".to_string()];
    println!("The value of bookSlice is: {:?}", book_slice);

    let mut stone_cold: String = String::from("Hell, ");
    stone_cold.push_str("yeah!");
    println!("Stone Cold says: {}", stone_cold);

    let sum = add(45, 55);
    println!("The sum is: {}", sum);
}

fn add(x: i32, y: i32) -> i32 {
    x + y
}