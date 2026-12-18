use std::io;

fn main() -> io::Result<()> {
    println!("Enter your name:");
    let mut name = String::new();
    io::stdin().read_line(&mut name)?;
    let name = name.trim();
    let player = if name.is_empty() { "Guest" } else { name };
    println!("Welcome to TypeRush, {player}!");

    let prompt = "Rust makes programming fun.";
    println!("Type this sentence and press Enter:");
    println!("{prompt}");

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    // Remove Enter, but keep any spaces the player typed.
    let typed = input.trim_end_matches(['\r', '\n']);
    if typed == prompt {
        println!("Perfect match!");
    } else {
        println!("You typed {typed:?}. Try again!");
    }

    Ok(())
}
