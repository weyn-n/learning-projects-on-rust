fn line() {
    let mut num = 50;
    println!("Number: {}", num);

    num = 200;
    println!("Number: {}", num);

    let num = "hello";
    println!("{}", num);

    let num = 1.5;
    println!("Number: {}", num);

    let something: bool = true;
    println!("{}", something);

    let sym: char = '%';
    println!("Sym: {}", sym);
}


fn main() {
    line();

    println!("Hello, world!");
}