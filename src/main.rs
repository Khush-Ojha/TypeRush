use std::io;

fn main() -> io::Result<()> {
    let prompt = "Rust makes programming fun.";
    println!("Welcome to TypeRush!");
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
