fn main() {
    // Vector 
    //Definition
    let mut v: Vec<i32> = Vec::new();
    let a = vec!([1, 2, 3]);
    v.push(1);
    v.push(3);
    v.push(7);
    println!("Display vector a : {a:?}");

    // Indexing and reading elements
    println!("Diplaying vector v : {v:?}");
    let second: &i32 = &v[1];
    println!("Second element is {second}.");
    
    let first: Option<&i32> = v.get(0);
    match first {
        Some(first) => println!("First element is : {first}."),
        None => println!("There is no first element."),
    }
}
