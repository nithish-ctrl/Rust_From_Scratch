use std::io;
use std::collections::HashMap;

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

    /*
    Exercise - 1
    Given a list of integers, use a vector and return the median (when sorted the value of the middle position), and mode (the value that occurs most often; a hash map will be helpful here) of the list. 
    */
    let mut number = String::new();
    println!("Enter the number of integers : ");
    io::stdin().read_line(&mut number).expect("Failed to take the number");
    
    let count: usize = number.trim().parse().expect("Enter a valid number");

    let mut num_list: Vec<i32> = Vec::new();
    for _i in 1..=count {
        let mut input = String::new();
        println!("Enter the number to add to the list : ");
        io::stdin().read_line(&mut input).expect("Failed to add this number.");
        let parsed_num = input.trim().parse().expect("Enter a valid number.");
        num_list.push(parsed_num)
    }
    println!("The list of numbers are : {num_list:?}");
    println!("Pushing is done successfully.");

    num_list.sort();
    
    let mid = count/2;
    if count % 2 == 0 {
        let median = ((num_list[mid-1] + num_list[mid])) as f64/2.0;
        println!("The median value of the given list is {}", median);
    } else {
        println!("The median of the the given list is : {}", num_list[mid] as f64);
    }


    /* 
    Exercise - 2
    Convert strings to Pig Latin, The first consonant of each word is moved to the end of the word and ay is added, so first becomes irst-ay. Words that start with a vowel have hay added to the end 
    instead (apple becomes apple-hay). Keep in mind the details about UTF-8 encoding.
    */ 


    /*
    Exercise - 3
    Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company; for example, "Add sally to engineering" or "add amir to sales". 
    Then, let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically.
    */ 
}
