fn main() {
    let text = String::from("I don't know what I can write here");

    let new_text = text.clone();

    println!("{}", new_text);
    println!("{}", text);
}
