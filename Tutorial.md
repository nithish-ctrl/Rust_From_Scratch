# Rust from Scratch 

Lets learn Rust from Scratch 
Will speed through the concepts or stright up implementation

I will write the thought process here and the content I'm learning here with small code snippets. 

I am following this youtube video : link
The implementation may contain the mix of the code of this video and my personal implementation around them. 

Cargo is built on top of rustc
We can straight up make a rust file in a dir and run it using rustc <file_name>.
We can also create a project using cargo new <folder_name>
The folder will have a src file and a cargo.toml. cargo.lock file.
src file is where all the code goes.
Cargo.toml file is used to list all the versionings and dependencies to use in the code. 
Cargo.lock is to lock the package to any specific versioning. 
src file will contain the main.rs file. 
Also there will be a target folder created everytime run the code. 
There will also be a .gitignore file created with /target in it to avoid push the target folder to git. 

Lets start coding now, 
``` rust
fn main(){
    println!("Hello World");
}
```

Println! is a macro, any macro can be indicated using the '!' mark behind it. 

``` rust
fn main(){
    let name = "Sniggy";
    println!("Name : {name}");
}
```

Variables are immutable by default by rust unless we expilictly say so while we define them. Any tries to change a immutable variable results in an error as it should. 

``` rust
fn main(){
    let mut name = "Sniggy";
    println!("Name : {name}");

    name = "Snigdha";
    println!("Name : {name}");
}
```

Printing a varible within a string can be done two ways : 

``` rust 
println!("Her name is {name}");

OR 

println("Her name is {}", name);
```

When to use which one : 
1. Direct usage of the name inside the curly braces can be used when we are directly using the variable. 

2. Using the variable followed by comma is to be followed when we call a function or any operation is carried out instead of just directly calling the variable.

``` rust 
fn main(){
    let mut first_name = "Nithish";
    let mut last_name = "Ravichandran";
    println!("My first name is {first_name} and my last name is {last_name}.");
    println!("My first name is {} and my last name is {}", first_name.to_lowercase(), last_name);
}
```

Let's implement some arrays
``` rust 
fn main(){
    let data = [1, 2, 4, 5, 6];
    println!("{data}");
}
```
This will give an error, we can use :? to avoid this. This will enable debug format, it is not good practise to use it to print in some application. This is merely to print the variable to the terminal to see it without getting any custom control for the data showing up. 

``` rust
println!("{data:?}");
```
Any string we made earlier are called a literal, that will be a constant value in your executable. Theres a way to make dynamic strings. 

``` rust
fn main(){
    let mut name = String::from("Snigdha");
    println!("");
}
```
This String method can be used to define the value like above or while we are taking input from the user when we don't know the value in advance. 

``` rust 
fn main(){
    let name = String::new();
    println!("{name}"); // This will print an empty string. 
}
```

Let's read some input from the user now, 

``` rust 
use std::io;
fn main(){
    println!("Whats your name :");
    let mut name = String::new();
    io::stdin().read_line(name);
}
```
This gives an error because we need to pass the mutable reference and not the string itself. Also the variable has to be defined mutable. 

``` rust 
io.stdin().read_line(&mut name);
```

We can add an expect to reply when a error pops up. 

``` rust
use std::io; 
fn main(){
    io::stdin().read_line(&mut name).expect("Error reading the name.");
    println!("The name is : {}", name.trim());
}
```
### Loops

1. loop 
This loop will run till the break command is reached. It has to be explicitly broken. 
``` rust 
loop {
    break;
}
```

2. for
This loop will run for specific number of times.
``` rust
// With an iter : '=' sign indicates that the upper limit is also included. 
for i in 1..=5 {
    println!("{i}"); 
}

// To loop through an array
for number in numbers{
    println!("{number}");
}
```

3. while
This loop will run as long as the condition is true. 
``` rust 
while iter <= max_number {
    println("The iter:{} is smaller than max_num:{}", iter, max_number);
}
```


### Structs and Collections 
Covering some collections and structs 

Lets build a small game and implement them. 
The file for this is 'Shadow_Lord'. 

Enum Definition : 
``` rust 
enum CharacterClass {
    Warrior = 1,
    Mage,
    Rogue,
}
```

We can assign values to them, like how we did to warrior. Other values will get incremented to one in sequential order even if we did not assign them values. 

Usage : 
``` rust
let character1 = ("Mongrel", CharacterClass::Warrior, 100, 50);
let character2 = ("Azure", CharacterClass::Mage, 75, 55);
```
The elements inside the tuple are Character name, Character class, Health of the Character, Mana of the character. 

#### Traits 

We will look into Display Trait 
- We can custom implement a trait for the character class. This enables us to define how the enum values should be formatted when printed using the {} format specifier. 

- We can also use the Debug trait, this is useful for debugging purposes, while the custom trait is useful for user-facing output. 

``` rust 
// Debug trait 
#[derive(Debug)]

// Custom implementation
impl fmt::Display for CharacterClass{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::result{
        match self{
            CharacterClass::Warrior => write!(f, "Warrior - Tank or the elegant sword type."),
            CharacterClass::Mage => write!(f, "Mage - Uses magic as the weapon"),
            CharacterClass::Rogue => write!(f, "Rogue - Brawler, no elegancy, ruthless swings and dirty moves."),
            CharacterClass::Assassin => write!(f, "Assassin - One attack to eliminate the enemy, more of hide and attack."),
            CharacterClass::Healer => write!(f, "Healer - To heal the troops in the army, does minimal to no damage and has insane health stats."),
        }
    }
}
```
The string above will be displayed for its corresponding character class. 

### Arrays 

Collections of items. 

Defining an array : 
``` rust 
let characters = [character1, character2];
```

Accesing elements from an array : 

``` rust 
for character in characters{
    println!("Character Name : {}", character.0);
    println!("Character Class : {}", character.1);
    println!("Character Health : {}", character.2);
    println!("Character Mana : {}", character.3);
}
```
We use dot notation to access elements from an array. 
The output of them will be dependent on the trait we used for display.

Array defintion with fixed size and type
``` rust
let mut map = [[0; 5]; 5];
println!("Map : {map:?}");

map[2][4] = 1;
map[3][4] = 3;
```

Accessing elements in a array 
``` rust
for row in map{
    println!("{row:?}");
}
```

### Vector definition and pushing elements into vectors
``` rust 
let mut kill: Vec<(String, i32)> = Vec::new();
kill.push(("Goblin".to_string(), 10));
kill.push(("Orc".to_string(), 20));

println!("Killed Mobs : {:?}", kill);
```

Lets make a vector called unlocked pokemons and walk through the map and push the the pokemon founds in the map into it. 

``` rust
enum PokemonClass {
    Pikachu = 1,
    Charmander = 2,
    Chikorita = 3,
    Abra = 4,
}

impl PokemonClass{
    fn from_map(num : u8) -> PokemonClass {
        match num {
            1 => PokemonClass::Pikachu,
            2 => PokemonClass::Charmander,
            3 => PokemonClass::Charizard,
            4 => PokemonClass::Blastoise,
            _ => panic!("Invalid Pokemon "),
        }
    }
}

let mut unlocked: Vec<PokemonClass> = Vec::new();

let mut data = map[2][4];
unlocked.push(PokemonClass::from_map(data));
unlocked.push(PokemonClass::from_map(data));
println!("Unlocked Pokemons : {:?}", unlocked);
```

This could also be done with a rust crate 

``` rust 
use num_derive::FromPrimitive;
use num_traits::FromPrimitive;

data = map[3][4];
unlocked.push(PokemonClass::from_u8(data).unwrap());
println!("Unlocked Pokemons from map : {:?}", unlocked);
```

Lets let a loop now to walk through the map and unlock 5 pokemons. 

``` rust
// Pokedex logic
while unlocked.len() < 5 {
    println!("Search for an X Y position in the map 0-4 (example input : 2 3) : ");
    
    let mut input = String::new();
    match io::stdin().readline(&mut input){
        Ok(_) => {

        }
        Err(_) => {
            println!("Failed to read the line");
        }
    }

    let parts: Vec<&str> = input.trim().split_whitespaces().collect();

    if parts.len() != 2 {
        println!("invalid input, please provide two numbers separtely");
        continue;
    }

    let (x,y) = match (parts[0].parse::<u8>(), part[1].parse::<u8>()){
        (Ok(x), Ok(y)) => (x, y);
        _ => {
            println!("Invalid Input ");
            continue;
        }
    };

    if x>=5 || y>=5 {
        println!("Invalid index");
        continue;
    }

    data = map[x as usize][y as usize];

    let pokemon = match PokemonClass::from_u8(data){
        Some(pokemon) => pokemon,
        None => {
            println!("No character found at this position.");
            continue;
        }
    };

    unlocked.push(pokemon);
    map[x for usize][y for usize] = 0;

    println!("{data:?} is found at the position {{x}, {y}} and the corresponding pokemons are unlocked : {unlocked:?}", unlocked);
}
println!("You found the required numbers of pokemon Congrats");
```

### Hash map and its definition









### Scope 
Basically where the defined variables and functions or constants are valid or could be called and utilised. 

### Reference

```  rust 
fn main(){
    let name = String::from("Snigdha");
    let n = &name;
    println!("{n}");
}
```

### Lifetime 

``` rust 
fn main(){
    let n : &String;
    {
        let name = String::from("Snigdha");
        n = &name;
    }
    println!("{n}");
}
```

This would raise an error since the variable name does not does live long enough (Literally thats wot the compiler would say), thats because n is defined in a wider scope while name is not as referencing name to n will not exist after the scope of name exhausts - Rust wont allow this.

This can be avoided by two ways : 
1. Both of them existing in the same scope. 
``` rust 
fn main(){
    let n: &String;
    let name = String::from("Snigdha");
    n = &name;
    println("{n}");
}
```

2. Usage of the terms is within the existing of the variable with a smaller scope. 
``` rust 
fn main(){
    let n: &String;
    {
        let name = String::from("Snigdha");
        n = &name;
        println!("{n}");
    }
}
```

We have define them in the same scope or ensure the usage of the variables are within the lifetime of the variables involved. 

### Ownership 
This is an approach to memory management that rust uses instead of a garbage collector. 

``` rust 
fn main(){
    let first = String::from("Snigdha");
    let name = first;
    println!("{first}") // Raises an error
}
```
This raises an error since rust drops the value of first the moment it is assigned to name.

``` rust 
fn main(){
    let score = 50;
    let points = score;
    println!("{score}") // This works
}
```
This works and does not raise an error, here they are being copied instead of being moved. They are like two independent variables who just happen to have same values. Some type will copy while other wont, how do we know which of them copy and which of them will be moved. 

Whenever copy happens they will have same value but different address in the memory so they can be changed independently. String cannot implement copy. But it does have a clone implementation which have to be explicitly called. 

``` rust 
fn main(){
    let name = String::from("Snigdha");
    let name2 = name.clone();
    println!("{name} and {name2}");
}
```

But the best way to not invoke clone and use them from the same memory address for types that move data is Reference. 

``` rust 
fn main(){
    let name = String::from("Snigdha");
    let name2 = &name
    println!("{name} is the original name and {name2} is the referenced name.");
}
```
We can also make mutliple references of the same data. 

``` rust 
fn main(){
    let name = String::from("Snigdha");
    let name2 = &name
    let name3 = &name
    let name4 = &name
    let name5 = &name
    println!("{name} is the original name and {name2}, {name3}, {name4}, {name5} are the referenced name.");
}
```
There can be multiple references of the same data as long as they are read only aka immutable reference of the data. There are also mutable references but they cannot co exist with other mutable references or immutable refernces in a scope. Multiple immutable references can exist in a scope without any errors. 

``` rust 
fn main(){
    let mut name = String::from("Snigdha"); // Mutuable data
    let name1 = &mut name;
    *name1 = String::from("Snigdha Itla"); // Dereferencing data with a asterik *. 
    println!("Name : {name}");
}
```
Similarly, we cant access the value and its mutable reference at the same time. 

``` rust 
let mut name = String::from("Smigdha");
let name1 = &mut name;
*name1 = String::from("Snigdha Itla");
println!("Name : (name), Referenced Name : {name1}");
```
The above code would raise an error because we tried to use the value and its mutable reference at the same time. 
This is due to non lexical lifetimes. 

``` rust 
let mut name = String::from("Snigdha");
let name1 = &mut name;
*name1 = String::from("Snigdha Itla");
println!("{name1}");
println!("{name}");
```
The above code would work because the lifetime of the reference ends with its last usage which is basically the first print statement. The mutable reference lifetime ends here. So, its fine to use the original data after this. 

So in summary, we can use one mutable reference or multiple immutable references. Also, the value reference should be valid like the reference cannot outlive the data. 

### Functions & Ownership
If we try to pass a parameter to a function, the value gets passed from the value to the function. 

``` rust 
fn greet(frstName : &String, lstName: &String){
    println!("Hello, {frstName} {lstName}. It is nice meeting you.");
}

fn main(){
    let first_name = String::from("Snigdha");
    let last_name = String::from("Itla");
    greet(&first_name, &last_name);
}
```

We used reference here because the value gets moved to the function. The other option is would be to return the input value from the string and assign it back to the input variables. 

``` rust 
fn greet(frstName : String, lstName : String) -> (String, String) {
    println!("Hello, {frstName} {lstName}. It is nice meeting you.");
    return (frstName, lstName)
}

fn main(){
    let mut first_name = "Snigdha";
    let mut last_name = "Itla";
    first_name, last_name = greet(first_name, last_name);
}
```

Lets create a function where we generate data inside that and return it to the variables. 

``` rust 
fn generate_names() -> (String, String){
    let first = String::from("Snigdha");
    let last = String::from("Itla");
}

fn main(){
    let (mut first, mut last) = generate_names();
    println!("Hello {first} {last}.");
}
```
### Mutable Parameters
Basically we pass some data to a function and they have the ability to modify this data. 

``` rust 
use std::mem;

fn swap(first: &mut String, last: &mut String){
    mem::swap(first, last);
}

fn main(){
    let mut first_name = "Snigdha";
    let mut last_name = "Itla";
    swap(&mut first_name, &mut last_name);
}
```

### Slices
Basically access a part of a string or an array instead of the whole string or array. 

``` rust
fn main(){
    let name = String::from("Snigdha Itla");
    let last = &name[9..];

    println!("The name is {name} and last name is {last}");
}
```

This is the second string type and this is what we use as a string literal.

``` rust 
let name = "Snigdha"; // This is a string slice data type. 
```

The String is a dynamic string type. Mostly in the functions, the parameters are defined as string slices instead of String. We can reference this string literals using &str while we use &String for String. 

``` rust 
fn greet(frst: &str, lst: &str){
    println!("Hello {frst} {lst}, nice meeting you.");
}

fn main(){
    let first = "Snigdha";
    let last = "Itla";
    greet(&first, &last)
}
```
Or we can also use the .as_str()

``` rust
fn greet(frst: &str, lst: &str){
    println!("Hello {frst} {lst}, nice meeting you.");
}

fn main(){
    let first = String::from("Snigdha");
    let last = String::from("Itla");
    greet(&first.as_str(), &last.as_str())
}
```

## Structs to Structure related data 

Defining and instantiating structs

``` rust
struct User {
    active : bool,
    username : String,
    email : String,
    sign_in_count : u64,
}
```
The elements inside the curly brackets are called fields. We need to create an instance of the struct by specifying contrete values for each fields to use it. 
We dont have to specify the fields in the same order as they are defined in the struct defintion. 

Creating an instance 
``` rust 
let user1 = User {
    active : true,
    username : String::from("Snigdha Itla"),
    email : String::from("Snigdha@gmail.com");
    sign_in_count : 1,
}
```
Accessing element from the instance. 
``` rust 
let user1.email = String::from("Sniggy@gmail.com");
```
The entire instance must be mutable. 

A function to make a struct instance by taking in some input. 

``` rust 
fn make_user(username : String, email : String) -> User {
    User {
        active : true,
        username : username,
        email : email,
        sign_in_count = 1,
    }
}
```
Using the Field init shorthand 
Since the function parameter and the struct field names are exactly the same, we can use field init shorthand syntax to rewrite build_user. 

``` rust
fn make_user(email : String, username: String) -> User {
    User {
        active : true,
        username, 
        email, 
        sign_in_count: 1,
    }
}
```

Creating Instances with Struct Update syntax

``` rust 
fn main(){
    let user2 = User {
        active : user1.active,
        username : user1.username,
        email : String::from("Sniggy@gmail.com"),
        sign_in_count : user1.sign_in_count,
    };
}
```

We can write this using,

``` rust 
fn main(){
    let user2 = User {
        email : "Sniggy@gmail.com",
        ..user1
    };
}
```
The ..user1 should come in the end after specifying the fields with different values. 
Also, this works just like assigning data, which means the value gets moved. 

Only the field where we defined like email above were not created by moving. So basically every field except email of the user1 instance cant be accessed because they have been moved to user2. 
Also only those types that will be moved (like has a heap presence or not just stack) will be moved. Other will be copied just like how assignment works. 

#### Creating Different Types with Tuple Struct
These are basically to create tuples with a name and differentiate them from other tuples, you only have to specify the type inside them.  

``` rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main(){
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
}
```

Each struct we define are its own type even though the fields we use internally are the same type. So a function that takes one struct as parameter can not take the other one. 
Also tuple structs are similar to tuple in terms of destruturing them. While we can also use the dot notation to access them like structs in general. To destructure the tuple struct, we need to name the type of the struct. 
Example : Point(x, y, z) = origin

#### Defining Unit like Structs 
Defining structs that done have any fields. They are called so because they are similar to (). 
They are useful when we have to implement a trait on some type but we dont have any data to store in the type itself. 

``` rust 
struct AlwaysEqual;

fn main(){
    let subject = AlwaysEqual;
}
```

We can use them without any curly braces or parenthesis in definition, and we will implement behaviour in such a way that AlwaysEqual is always equal to every instance of any other type. 

#### Ownership of struct data 
We used String data type instead of &str string slice type, we chose this because we want each instance of this struct to own all of its data and for that data to be valid for as long as the entire struct is valid. 

Structs can also store references to data owned by something else. We will have to use lifetimes for this. Lifetime ensures that the data referenced by struct is valid as long as the struct is. If we try to store reference in a struct without specifying lifetimes, the complier will raise a 'expected named lifetime specifier'. We can fix them but right now we will just use String types. 

``` rust 
fn main(){
    let width1 = 30;
    let height1 = 50;

    println!("The area of the reactangle is {}", area(width1, height1));
}

fn area(width : u32, height : u32) -> {
    width * height;
}
```

Refactoring this with tuples
``` rust 
fn main(){
    let rect1 = (30, 50);

    println!("The area of the rectangle is {} square pixels.",
    area(rect1));
}

fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
```

Refactoring this with structs
``` rust 
struct Rectangle {
    width: u32,
    height: u32,
}

fn main(){
    let rectangle1 = Rectangle{
        width: 30,
        height: 50,
    };

    println("The area of the rectangle is {} square pixels.", 
    area(&rectangle1));
}

fn area(rectangle : &Rectangle)-> u32 {
    rectangle.width * rectangle.height
}
```

#### Adding functionality with derived traits
We cannot print an whole struct using the println! macro like we do usually, we can access the elements from it and print or do an operation of them and print, also use them in a function and print the result but we cannot print the struct itself directly. 

``` rust
println!("The rect1 struct : {rect1}");
```

This gives an error, generally println macro does a lot of formatting, and by default, the curly braces tell the macro to use formatting known as Display: output. But since structs have more than one possibilties such as "Do we need to show the commas, Do we need to show the curly braces, etc", so struct does not have a provided implementation of Display to use with println! and the {} placeholder. 

Instead we use, 

``` rust 
println!("rect1 is {rect1:?}");
```
The use of specifier :? inside the curly brackets tell the println! that the output format called Debug should be used. The Debug trait enables us to print out struct in a way that is useful for developers so that we can see its value while our debugging our code. 

And now we again get an error, because rust does include the functionality to print out the debugging information, but we have to explicitly opt in to make the functionality available for thr struct. so we add the outer attribute #[derive(Debug)] before the struct definition. 

In longer structs, we use {:#?} instead of {:?} in the println!.

We can also use Debug format is to use the dbg! macro, which takes ownership of an expression unlike println which takes reference. dbg! macro prints the file and line number of where that dbg! macro call occurs in your code along with the resulant value of that expression, and returns ownership of the value. 

Println prints to the standard output console stream (stdout), while dbg! macro prints to the standard error console stream (stderr).

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main(){
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };

    dbg!(&rect1);
}
```

dbg! returns ownership of the experssion's value, the width field will get the same value as if we didn't have the dbg! call. We dont want dbg! to take ownership of rect1, so we use a reference to rect1 in the next call. 

#### Methods 
Methods are similar to functions, we use fn keyword and a name, they can have parameters and return value and they contain some code that's run when the method is called somewhere else. Unlike functions, methods are defined within context of a struct (or an enum or a trait object) and their first parameter is always self which represents the instance of the strict the method is being called on. 

``` rust 
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main(){
    let rect1 = Rectangle {
        width : 30,
        height : 50,
    };

    println!("The area of the rectangle {} square pixels.", 
    rect1.area()
    );
}
```
We can choose to give a method the same name as the one of the struct's field, there will be no error. Rust can differentiate between them in dot notation since field variables does not need a parentheses but the method does need it. 

These type of methods with name are called getters. 
Also, rust does not have an equivalent to the -> operator, instead rust has a feature called automatic referencing and dereferencing. Calling methods is one of the few places in rust with this behaviour. 
Ex : 
p1.distance(&p2) and (&p1).distance(&p2) are both the same. 

Rust automatically adds in &, &mut or * so  that object matches the signature of the method. 

#### Methods with more parameters 
Lets make a second method that returbs true if one rectangle can hold another rectangle and return false if they cant. 
``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main(){
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle {
        width: 20,
        height: 10,
    };

    let rect3 = Rectangle {
        width: 25,
        height: 60,
    };

    println!("The rectangle 1 can hold rectangle 2 : {}", rect1.can_hold(rect2));
    println!("The rectangle 1 can hold rectangle 3 : {}", rect1.can_hold(rect2));
}
```

#### Associated Functions
All functions defined inside the impl blocks are called associated functions because they are associated with the type named after the impl. We can also define associated functions that dont have self as their first parameter(and thus are not methods) because they dont need an instance of the type to work with. 

Associated functions that are'nt method are often used for construtors that will return a new instance of the struct. They are often called new, but new is not a special name and is not built into the language. 

``` rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
```
The Self keyword in the return type and in the body of the function are aliases for the type names after the impl keyword. We use :: syntax with the struct name to call this function. 

``` rust 
let sq = Rectangle::square(3);
```
This function is namespaced by the struct: The :: syntax is for both associated functions and namespaces created by modules.

#### Multiple impl Blocks 
There is no need right now to use multiple impl in the example given below, later we will see why we need them. 
``` rust 
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
```

## Enums and Pattern Matching 
Enumeration also known as Enums, allows to define a type by enumerating its possible variants. 

#### Definition of Enum
Enums give a way of saying a value is one of the possible set of values. 

``` rust
enum IPAddress {
    V4,
    V6,
}
```
IPAddress is now a custom data type that we can use elsewhere in our code. 

#### Enum Values
We will create instances for each of the variants. 
``` rust
let four = IPAddress::V4;
let six = IPAddress::V6;
```
The variants of the enum are namespaced under its identifier, and we use a double colon to separate the two. 

``` rust
fn route(ip_kind: IPAddress) {
} 
```
Lets use structs to solve this.
``` rust
enum IPKind {
    V4,
    V6,
}

struct IPAddr {
    kind: IPKind,
    address: String,
}

fn main() {
    let home = IPAddr {
        kind: IPKind::V4,
        address: String::from("127.0.0.1"),
    }

    let loopback = IPAddr {
        kind: IPKind::V6,
        address: String::from("::1"),
    }
}
```
But we can just enum is more concise. Rather than an enum inside a struct, we can put data directly into each enum variant. 

``` rust
enum IPAddress {
    V4(String),
    V6(String),
}

let home = IPAddress::V4(String::from("127.0.0.1"));
let loopback = IPAddress::V6(String::from("::1"));
```
This definition of enum says that both V4 and V6 variants will have associated String value. There's another advantage to using a enum rather an struct: Each variant can have different types and amounts of associated data. 

``` rust
enum IPAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main(){
    let home = IPAddr::V4(127, 0, 0, 1);
    let loopback = IPAddr::V6(String::from("::1"));
}
```
We can put any kind of data into enum variant : Strings, numeric types or structs. We can even include another enum. Std library already has its own IPAddr struct and enums, we will have conflict if we try to use the same name after adding the std library into the scope. 

``` rust
enum Message {
    Quit, 
    Move {x: i32, y: i32},
    Write(String),
    ChangeColor(i32, i32, i32),
}
```
Quit has no data associated with it all, Move has named field like struct does, Write included a single string, ChangeColor includes three i32 values. 

We can define methods on enums like we did for structs too. 
``` rust
impl Message {
    fn call(&self){
        // Method body to be here
    }
}

fn main(){
    let m = Message::Write(String::from("Hello"));
    m.call();
}
```
The body of the method would use self to get the value that we called the method on.

#### Option Enum
This is another enum defined by the standard library. The Option type encodes the very common scenario in which value could be something, or it could be nothing. 
This is to prevent bugs in cases like printing details from a non-empty list and an empty list. So this functionality can prevent bugs. 
Rust does not have a null feature, its very easy to use a null value as a non-null value and end up with an error. But null is very useful. A null is a value that is currently invalid or absent for some reason. 
Rust does not have nulls, but it does have an enum that can encode the concept of a value being present or absent. This enum is Option<T>. 

``` rust
enum Option<T> {
    None,
    Some(T)
}
```
Option<T> enum is so useful that its even included in the prelude. We dont have to include it in the prelude. Its variants are also included in the prelude: You can use Some and None directly without the Option:: prefix. The Option<T> enum is still just a regular enum, and Some(T) and None are all still variants of type Option<T>. 
The <T> syntax is a feature of Rust we havent talked about yet. Its a generic type parameter. <T> means that the Some variant of the Option enum can hold one piece of data of any type, and that each concrete type that gets used in place of T makes the overall Option<T> type a different type.
``` rust
let some_number = Some(5);
let some_char = Some('e');
let absent_number: Option<i32> = None;
```
The compiler can infer the type from the data we pass into them but we need to mention the type if we are gonna pass None into a variant. 
Also Option(T) and T are not the same type where T is any type. So basically we have to convert an Option<T> to a T type before we can perform T operations with it. This prevents assumption that something is null when it is not. So everywhere the type is not Option<T>, we can safely assume that its not null. And whenever we use Option<T> for null values we need to handle the null case. Option<T> has a large number of methods that are useful. So to use Option<T> value, we have to code to handle each variant. To run something when its T and something to run when its None value. 

The match expression is a control flow construct that does just this when used with enums: It will run different code depending on which variant of the enum it has, and that code can use the data inside the matching value. 

#### Match Control Flow Construct
Match is a control flow construct that allows us to compare a value against a series of patterns and then execute code based on which pattern matches. Patterns can be made up of literal values, variable names, wildcards, and many other things. Patterns flowing into match, will execute the first code block that fits. 
``` rust
enum Coin {
    Penny, 
    Nickel,
    Dime, 
    Quarter,
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```
Match has two arms : Pattern and Code. The first arm here has a pattern and the "=>" operator which separates the pattern and the code to run. The code in this case is just a number but they could be anything and each arm are separated from each other by a comma. 
We can use curly braces on the code part if its multiple lines of code. 

#### Patterns that bind to values
Match can bind the parts of the values that match the pattern, this is how we extract values out of enum variants. We can make the variant if enum hold data. 

``` rust
#[derive(Debug)]
enum PokemonCard {
    Normal, 
    Rare,
    Epic, 
    Legendary,
}

enum Cartoon {
    Beyblade,
    Pokemon(PokemonCard),
}

fn Cartoon_value(cartoon : Cartoon) {
    match card {
        Cartoon::Beyblade => 10,
        Cartoon::Pokemon(pokecard) => {
            println!("Pokemon cards from {pokecard:?}!");
        }
    }
}
```

#### Option<T> match Pattern
We can handle Option<T> using match. Instead of comparing pokemon cards, we will compare the variants of Option<T>. 
``` rust
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i+1),
    }
}

let five = Some(5);
let six = plus_one(five);
let none = plus_one(None);
```

#### Matches are exhaustive 
The arm's patterns must cover all possibilities. If we remove the None variant in the match above and try to run it, it wont work because we have not considered all the variants. Matches in Rust are exhaustive: We must consider every last possibility in order for the code to be valid. 

#### Catch-All Patterns and the_Placeholder
Using enums, we can also take special actions for a few particular values, but for all other values take one defau;t action. 
``` rust
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat();
    7 => remove_fancy_hat();
    other => move_player(other);
}

fn add_fancy_hat() {}
fn remove_fancy_hat() {}
fn move_player(num_spaces: u8) {}
```
Every other possible value, the pattern is the variable we've chosen to name other. The code that runs for the other arm uses the variable by passing it to the move_player function. The catch-all pattern meets the requirement that match must be exhaustive. We have to catch-all arm last because the patterns are evaluated in order. If we put catch-all arm before, other arms would never run, so rust will warn us. 
Rust also has a pattern we can use for catch-all, '_' is a special pattern that matches any value and does not bind to that value. 
``` rust
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat() {}
    7 => remove_fancy_hat() {}
    _ => reroll(),
}

fn add_fancy_hat(){}
fn remove_fancy_hat() {}
fn reroll() {}
```
Similarly, we can also express using the unit value (the empty tuple type). By this, we tell rust that does not need to run any code in case the patterns dont match. 
``` rust
let dice_roll = 9;
match dice_roll {
    3 => add_fancy_hat(),
    7 => remove_fancy_hat(),
    _ => (),
}
```

#### Concise Control Flow with if let and let...else
The if let is combination of if and let into a less verbose way to handle values that match one pattern while ignoring the rest. 
``` rust
let config_max = Some(3u8);
match config_max {
    Some(max) => println!("The maximum is configured to be {max}");
}
```
We can make this shorter using if let.
``` rust
let config_max = Some(3u8);
if let Some(max) = Config_max {
    println!("The maximum is configured to be {max}.");
}
```
The syntax if let takes a pattern and an expression separated by an equal sign. It works the same way as a match, where the expression is given to the match and the pattern is its first arm. In this case, the pattern is Some(max), and the max binds to the value inside the Some. We can then use the max in the body of the if let block in the same way we used max in the corresponding match arm. The code in the if let block only runs if the value matches the pattern. 
Usage of if let is basically less typing, less indentation and less boilerplate code. We also lose the exhaustive checking match enforces that ensures that you are not forgetiing to handle any cases. 
If let is basically simpler syntax for match that runs code when the value matches one pattern and ignores all other values. 
We can also use else with an if let. The block of code that goes with the else is same as the one that goes with '_' case in the match expression. 
``` rust
// Using match expression
let mut count = 0;
match cartoon {
    Cartoon::Pokemon(pokecards) => println!("Pokemon cards {pokecards:?}"),
    _ => count+=1,
}

// Using if let and else expression
let mut count = 0;
if let Cartoon::Pokemon(pokecard) = cartoon {
    println!("Pokemon cards {pokecards:?}");
} else {
    count += 1;
}
```

Further improvement 
``` rust
impl PokemonCard {
    fn existed_in(&self, year: u16) -> bool {
        PokemonCard::Normal => year >= 1917,
        PokemonCard::Epic => year>= 1947,
    }
}

// Now use if let to match 

fn describe_pokemon_card(card: Cartoon) -> Option<String> {
    if let Cartoon::Pokemon(card_type) = card {
        if card_type.existed_in(1905) {
            Some(format!("{card_type:?} is pretty old."))
        } else {
            Some(format!("{card_type:?} is relatively new."))
        }
    } else {
        None
    }
}
```
Let's utilize the fact that expressions produce a value because its hard to follow up branch wise. 

``` rust
fn describe_pokemon_card(card: Cartoon) -> Option<String> {
    let card_type = if let Cartoon::Pokemon(card_type) = card {
        state
    } else {
        return None;
    };
    if card_type.existed_in(1905) {
        Some(format!("{card_type:?} is pretty old."))
    } else {
        Some(format!("{card_type:?} is relatively new."))
    }
}
```
To make this pattern nicer to expresss, Rust has let..else. The let...else syntax takes the pattern on the left side and an expression on the right, very similar to if let, but it does not have an if branch, only an else branch. If the pattern matches, it will bind the value from the pattern in the outer scope and if it does not match then the program will flow into the else arm. 
``` rust
fn describe_pokemon_card(card: Cartoon) -> Option(String) {
    let Cartoon::Pokemon(cardtype) = card else {
        return None;
    };
    if cardtype.existed_in(1905) {
        Some(format!("{cardtype:?} is pretty old."))
    } else {
        Some(format!("{cardtype:?} is new relatively."))
    }
}
```

#### Summary 
We created custom types using enums and saw where we can use structs and where to use enums. We also saw the standard library's Option<T> type that we use to prevent errors. We saw how to use match or if let to extract values from enum depending on how many cases are required, we also saw let..else. 


## Packages, Crates and Modules 
We will writing a lot of code and it will be hard to organize them. We will use muliple modules and multiple files too. A package can contain multiple binary crates and optionally one library crate. As package grows, we can extract parts into separate crates that become external dependencies. Once we have implemented our operation, other code can call our code via its public interface without having to know its implementation details. We can define public and private parts which is encapsulation. 
There is module system to help us manage code and manage names in each scope. This module system consists of : 
1. Packages - Cargo feature that lets you build, test and share crates.
2. Crates - Tree of modules that produces a library or executables.
3. Modules and use - Lets us control the organisation, scope, and privacy of paths.
4. Paths - Way of naming an item, such as struct, function, or module.

#### Packages and Crates
A crate is the smallest amount of code that the rust compiler considers at a time. A crate can come in two forms : 
1. A binary crate
2. A library crate,
Binary crates are programs we can compile to an executable that we can run, such as a command line program or a server. Each must have a function called main that defines what happens when the executable runs. 
Library crates dont have a main function, they dont compile to an executable. They define functionality intended to be shared with multiple projects. 
Ex : rand crate
Most of the time, when we use crate we mean library crate as we use them interchangeability. 

The crate root is a source file that the rust compiler starts from the makes up the root module of your crate. 

A package is a bundle of one or more crates that provide a set of functionality. A package contains a Cargo.toml file that describes how to build those crates. Cargo is actually a package that contains the binary crate for the command line tool we've been using to build your code. A cargo package also contains a lib crate that the binary crate depends on. Other projects can depend on the Cargo library crate to use the same logic the Cargo command line uses.

A package can contain as much binary crates as we like but at most only one library crate. A package must contain at atleast at one crate, whether that's a library or binary crate. 
``` bash
cargo new my-project

ls my-project
```
Cargo follows a convention that src/main.rs is the crate root of a binary crate with the same name as the package. Similarly, Cargo knows that if the package directory contains src/lib.rs, the package contains a library crate with the same name as the package, and src/lib.rs is its crate root. Cargo passes the crate root files to rustc to build the library or binary. 

So, if a package contains src/main.rs then it has only binary crate, if a package contains src/main.rs and src/lib.rs, it has two crates: a binary crate and a library, both with the same name as the package. A package can have multiple binary crated by placing files in the srs/bin directory. Each file will be a separate binary crate. 

#### Control Scope and Privacy with Modules
Paths allows us to name paths. The use keyword brings a path into scope and the pub keword to make items public. 

##### Module Cheat Sheet
1. Start from the crate root : When compiling crate, the compiler first looks in the crate root file.

2. Declaring modules : In the crate root file, we can declare new modules. 
``` bash
mod garden
```
mod garden to create new modules, the compiler will look for the module's code in these places : 
- Inline, within the curly brackets that replace the semicolon following mod garden.
- In the file, src/garden.rs
- In the file, src/garden/mod.rs

3. Declaring submodules : In any file other than the crate root, we can declare sumodules. 
mod vegetables in src/garden to create new sub modules, the compiler will look for the module's code in these places : 
- Inline, within the curly brackets that replace the semicolon following mod garden.
- In the file, src/garden/vegetables.rs
- In the file, src/garden/vegetables/mod.rs

4. Paths to code in modules :  Once a module is part of our crate, we can refer to code in that module from anywhere else in the same crate, as long as the privacy rules allow, using the path to the code. 
Ex : brocolli type in the garden vegetables module can be found at crate::garden::vegetables::brocolli

5. Private vs Publis : Code within a module is private from its parent module by default. To make the module public, declare it with pub mod instead of mod. To make items within a public module public as well, use pub before its declarations. 

6. The use keyword : Within a scope, the use keywords creates shortcuts to items to reduce repetition of long paths. 
Ex: You access the brocolli, we need to use 'crate::garden::vegetables::brocolli' everytime. Instead we can do 'use crate::garden::vegetables::brocolli' and then just use 'brocolli' to make use of that scope. 


#### Grouping Related Code in Modules
Modules let us organize code within a crate for readability and easy reuse. Modules also allow us to control privacy of items because code within module is privacy by default. 

Lets learn by implementing,

``` powershell
cargo new restaurant --lib
```

``` rust
mod front_end {
    mod hosting {
        fn add_to_waitlist() {}
        fn seat_at_table() {}
    }

    mod serving {
        fn take_order() {}
        fn serve_order() {}
        fn take_payment() {}
    }
}
```
Modules body goes inside curly brackets. Inside modules, we can place other modules, modules can also hold definitions for other items, such as structs, enums, constants, etc.
Modules make code readable and easy to navigate for programmers. 

Also, src/main.rs and src/lib.rs are called crate roots. The reason for their name is that the contents of either of these two files form a module named crate at the root of the crate's module structure, known as module tree.

crate
|__ front_end
        |__ hosting
            |__ add_to_wait_list
            |__ seat_at_table
        |__ serving
            |__ take_order
            |__ serve_order
            |__ take_payment

Modules defined on the same module are called sibling. Ex : Hosting anf serving. Also Hosting and serving are childern of front_end module aka front_end module is the parent of hosting and serving modules. The whole tree is rooted at module called crate.

#### Paths for referring to an item in the Module Tree
We need path to navigate in the module tree. There are two paths : 
1. Absolute Path : Full path starting from crate root. For code from an external crate, the absolute path begins with the crate name, and for code from the current crate, it starts with the literal crate.

2. Relative Path : Starts from the current module and uses Self, super or an identifier in the current module.

Both absolute and relative paths are followed by one or more identifiers separated by double colons (::).

Now lets try to access our module from restaurant folder and also learn more about pub.
``` rust
mod front_end {
    mod hosting {
        fn add_to_waitlist() {}
    }
}
pub fn seat_at_table() {
        // Absolute path
        crate::front_end::hosting::add_to_waitlist();

        // Relative path
        front_end::hosting::add_to_waitlist();
    }
```

Annotated the remaining in the tab, will add them from page 169-187 in tab notes.

## Collections
Rust's standard library includes a number of very useful data structures called collections. Collections can contain multiple values. Unlike the built-in array and tuple types, the data these collections point to is stored on the heap, which means the amount of data does not need to be known at compile time abd can grow or shrink as program runs. 
Three collections often used :
1. Vector - store variable number of values next to each other in memory.
2. String - collections of characters
3. Hashmap - associate a value with a specific key. Its a particular implementation of the more general data structure called a map.

### Sorting List of values with vectors 
Vectors store variable number of values next to each other in memory, and vectors can only store values of the same type.
``` rust
// Definition 
let v: Vec<i32> = Vec::new();
```
This is type annotation we use to create a vector when we dont have the values yet.
``` rust
let v = vec![1, 2, 3];
```
This is when we know the values, we dont have to specify the type. The default integer type is i32. 

``` rust
// updating a vector 
let mut v = Vec::new();
v.push(5);
v.push(6);
v.push(7);
v.push(8);

// Reading elements of vectors 
// 1. Via indexing
// 2. Using the get method

let v = vec![1, 2, 3, 4];
let third: &i32 = &v[2];

let third: Option<&i32> = v.get(2);
match third {
    Some(third) => println!("The third element is {third}."),
    None => println!("There is no third element."),
}
```
The indexing method would panic for a index that does not exist while get method returns None without panic for an index method that does not exist.

We cant use mutable ref and immutable ref in the same scope, that holds true for vector as well. 
``` rust
let mut v = vec!([1, 2, 3, 4]);
let first = &v[0];
v.push(7);
```
This raises an error since referencing an element is immutable ref and pushing requires a mutable reference. Because thats how vectors work, they store values right next to each other in memory, adding a new element onto the end of the vector might require allocating new memory and copying the old elements to the new space. If there is'nt enough room to put all elements next to each other where the vector is currently stored. In that case, the reference to the first element would be pointing to deallocated memory. The borrowing rules prevent programs from ending up in that situation.

``` rust
// Iterating over the vallues in a vector
let v = vec![100, 32, 57];
for i in &v {    // using immutable reference to access each element in a vector
    println!("{i}");
}

// We can also iterate over mutable references to each element in mutable vector in order to make changes to all elements.
let v = vec![100, 32, 57];
for i in &mut v {
    *i += 50;
}
```
We have use the dereferencing operator to get the value in i before we can use the += operator. 

In both the cases, trying to insert or remove raises an error since reference of the for loop prevents simultaneous modification of the whole vector. 

#### Using an Enum to store multiple types 
Since only same data types can be stored inside a vector, we can use enum whose various variants are defined under the same enum type. So when we need one type to represent elements of different types, we can define and use an enum. 

#### Dropping a vector drops its elements
A vector is freed when it goes out of scope. 
``` rust
{
    let v = vec![2, 4, 6, 8];
} // v goes out of scope and is freed here.
```
When a vector gets dropped, all its contents gets dropped. The references of the vectors are also valid only till the vector itself is valid. 

### Storing UTF-8 encoded text with Strings
Strings are implemented as a collection of bytes. 

#### Defining string 
Rust has only one string type in the core language, which is the string slice str. 
String literals are stored in the program's binary and are therefore string slices. 
The String type provided by Rust's std lib rather than coded into the core language, is a growable, mutable, owned, UTF-8 encoded string type. Both the String and string slices are UTF-8 encoded. 

#### Creating a new string 
Many operation of the Vec<T> are available with String as well because String is actually implemented as a wrapper around the vector of bytes with some extra guarantees, restrictions, and capabilities. 
``` rust
// Create a new, empty string
let mut s = String::new();

// Existing data to string literal
let data = "Initial contents";
let s = data.to_string();

let s = "literals directly".to_string();

// Using String::from
let s = String::from("Initial contents");
```
Strings are UTF-8 encoded, so we can include any properly encoded data in them. 

#### Updating a String
A String can grow in size and its contents can change. We can push data into it using + operator or the format! macro to concatenate String values.
``` rust
let mut s = String::from("Hello");
s.push_str(" World");
```
The push str method takes a string slice because we dont necessarily want to take ownership of the parameter.
``` rust
let mut s1 = String::from("Hello");
let s2 = "World";
s1.push_str(s2);
println!("s2 is {s2}");
```
The above code runs smoothly because the ownership movement does not happen. 

The push method takes a single character as a parameter and adds it to the String. 
``` rust
let mut s = String::from("LO");
s.push("L");
```
As a result, s will contain "LOL".

#### Concatenating with + or format!
``` rust
let s1 = String::from("Hello");
let s2 = String::from(" World!");

// Using + operator 
let s3 = s1 + &s2; // note s1 has been moved here and can no longer be used.
```
While using + operator, we have passed a reference of a s2 because we can only add a string slice to a String, we cant add two String values together. The + operator used the add method. 

Also the type of s2 is a &String and not &str here, but the compiler can coerce the &String into &str.  When we call the add method, Rust uses deref coercion, which here turns &s2 into &s2[..]. And since add does not take ownership of the s parameter(the parameter getting added - check the way add method is defined in offical lib), s2 will be valid String after the operation. And add takes ownership of self, thats why we pass s1 directly. And s1 will be moved into add call and will no longer be valid after that. 

``` rust
// Using + operator for multiple strings.
let s1 = String::from("Hello");
let s2 = String::from("World!");
let s3 = String::from("Welcome");

let s = s1 + "-" + &s2 + "-" + &s3;
```
So for simplicity, we use the format! macro.
``` rust
let s1 = String::from("Hello");
let s2 = String::from("World!");
let s3 = String::from("Welcome");

let s = format!("{s1}-{s2}-{s3}");
```
format! macro works like println!, but instead of printing the output to the screen, it returns a String with the contents. The code generated by format! macro uses references so that this call doesn't take ownership of any of its paramaters.

#### Indexing into Strings
We cannot index parts of the String using a indexing syntax. Rust Strings does not support indexing. We will understand this by learning how rust stores strings in memory.

#### Internal Representation
A String is a wrapper over a Vec<u8>. For a normal language like english the bytes stored can correlate with the length of the elements. But when we use complex letters then the bytes stored would be different, as each unicode scalar value in a string can take more than one byte of storage. The index into the string's byte will not always coorelate to a valid Unicode scalar value. Since, returning a byte value instead of the element of the String, Rust does not compile this code to prevent errors and confusion. 

#### Bytes, Scalar Values and Grapheme Clusters 
For UTF-8, there are actually three relevant ways to look at strings from Rust's perspective: as bytes, scalar values, and grapheme clusters (closest thing to what we would call letters).
1. Bytes - how computers store this data
2. Scalar - Unicode scalar values which are Rust's char type.
3. Grapheme - This would take the letters as the way they are in human language.

This is also one more reason rust doesn't allow us to index strings. 

#### Slicing Strings 
Indexing into a string is often a bad idea because its not clear what the return type of the string indexing operation should be: a byte value, a character, a grapheme cluster, or a string slice. So rust asks us to be more specific. We use a range inside the [] to create a string slice containing particular bytes.
If we try to slice only part of a character's bytes, rust would panic at runtime in the same way as if an invalid index were accessed in a vector.

We should use caution when creating string slices with ranges, because doing so can crash your program.

#### Iterating Over Strings
The best way to iterate on pieces of strings is to be explicit about whether you want characters or bytes. For individual Unicode scalar values, use the chars method, similarly we can also iterate over bytes.
``` rust
for c in "some_string".char(){
    println!("{c}");
}

for c in "some_string".bytes(){
    println!("{c}");
}
```
Note that valid Unicode scalar values maybe made up of more than 1 byte.


### Storing Keys with associated values in Hash Maps
The type Hashmap<K,V> stores a mapping of keys of type K to values of type V using a hashing function, which determines how it places these keys and values into memory.
Hash maps are useful when we want to look up data not by using an index, as we can with vectors, but by using a key that can be of any type.

#### Creating a New Hash Map
We can create one with new and add elements with insert.
``` rust
use std::collections::Hashmap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Red"), 20);
```
There is no built in macro to construct them. 
Just like vectors, hash maps store their data on the heap. Like vectors, hashmaps are homogeneous: All of the keys must have the same type, and all of the values must have the same type. 

#### Accessing Values in a Hash Map 
We can get a value out of the hashmap by providing its key to the get method. 
``` rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Red"), 20);

let team_name = String::from("Blue");
let score = scores.get(&team_name).copied().unwrap_or(0);
```
The get method returns an option<&V>. If there's no value for that key in the hashmap, get will return None. This program handles the Option by calling copied to get an Option<i32> rather than an Option<&i32>, then unwrap_or to set score to 0 if scores doesn't have an entry for the key.

We can iterate over each key-value pair in a hashmap in a similar manner as we do with vector, using a for loop.
``` rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Red"), 20);

for (key, value) in &scores {
    println!("{key} : {value}");
}
```
#### Managing ownership in Hash Maps
For types that implement copy trait like i32, the values are copied into the hash map. For owned values like String, the values will be moved and the hash map will be the owner of those values. 
``` rust
use std::collections::HashMap;

let field_name = String::from("Fav Color");
let field_value = String::from("Black");

let mut map = HashMap::new();
map.insert(field_name, field_value);
// field_name and field_value are invalid at this point. 
```
If we insert references to values into the hash map, the values wont be moved into the hash map. The values that reference point to must be valid for at least as long as the hashmap is valid.

#### Updating the Hash Map
Although the number of keys and value pairs is growable, each unqiue key can only have one value associated with it at a time (but not vice versa).
We have to handle some cases while we update data :

##### Overwriting a value
If we insert a key and a value into a hash map and then insert that same key with a different value, the value associated with the key will be replaced.
``` rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 10);
scores.insert(String::from("Blue"), 25);
println!("{scores:?}"); // We will get {"Blue" : 25}
```
##### Adding a key and value only if a key isn't present
If the key does exist in the hash map, the existing value should remain the way it is and if key does not exist insert it and a value for it. Hash maps have a special API called entry that takes the key you want to check as a parameter. The return value of the entry method is an enum called Entry that represents a value that might or might not exist. 

``` rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Blue"), 20);

scores.entry(String::from("Yellow")).or_insert(50);
scores.entry(String::from("Blue")).or_insert(50);

println!("{scores:?}"); // Prints : {"Yellow" : 50, "Blue" : 10};
```
The or_insert method on Entry is defined to return a mutable reference to the value for the corresponding Entry key if that key exists, and if not, it inserts the parameter as the new value for this key and returns a mutable reference to the new value. 

##### Updating a Value based on the Old Value
Another common use case for hash maps is to look up a key's value and then update it based on the old value. 
``` rust
use std::collections::HashMap;

let text = "Hello world wonderful world";
let mut map = HashMap::new();

for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count += 1;
}
println!("{map:?}");
```
The split_whitespace method returns an iterator over subslices, separated by whitespace, of the value in text. The or_insert method returns a mutable reference (&mut V) to the value of the specified key. Here we store that mutable reference in the count variable, so in order to assign that value, we must first dereference count using the asterisk(*). The mutable reference goes out of scope at the end of the for loop, so all of these changes are safe and allowed by borrowing rules. 

#### Hashing Functions
By default, HashMap uses a hashing function called SipHash that can provide resistance to denial-of-service (DoS) attacks involving hash tables. This is not the fastest hashing algorithm available, but the trade-off for better security that comes with the drop in performace is worth it. If we profile our code and find that the default hash function is too slow for your purposes, we can switch to another function by specifying a different hasher. A hasher is a type that implements the BuildHasher trait. 

#### Summary
-- Contains some exercises to learn the three collections --
Questions are done in the collections file.


## Error Handling
-- Highlighted and studied from tab -- 
- Types of Error 
- Where to use what 
- A bit about file handling 
- a lot more, etc

## Generic Types, Traits and Lifetimes
-- Covered and highlight in the notes -- 


## Writing Automated Tests
-- Covered and highlighted in the notes --

## An I/O Project: Building a Command Line Program
We will try making the command line search tool grep (globally search a regular expression and print). grep takes a string and a file path as arguments, it reads the file and looks for the string and find the lines containing the string and print those lines. 

### Accepting Command Line Arguments 
We will use std::env::args - returns an iterator of the command line arguments passed to minigrep. 

``` rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    dbg!(args);
}
```

Note that std::env::args will panic if any argument contains invalid Unicode. If your program needs to accept arguments containing invalid Unicode, use std::env::args_os instead. That function returns an iterator that produces OsString values instead of String values. We’ve chosen to use std::env::args here for simplicity because OsString values differ per platform and are more complex to work with than String values.

### Saving theargument values in variables 

``` rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let query = &args[1];
    let file_path = &args[2];

    println!("Searching for {query}");
    println!("In file {file_path}");
}
```

### Reading a File 
We will add the functionality to read the file specified in the file_path argument. 
Make a text file and add some text to it. 
And the code to read the file. 

``` rust
use std::env;
use std::fs;

fn main() {
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    println!("With text: \n{contents}");
}
```

We need std::fs to handle files. The fs::read_to_string takes the file_path, opens that file, and returns a value of type std::io::Result<String> that contains the file's contents.

### Refactoring to Improve Modularity and Error Handling

The functions takes too much functionality right now, lets break it into parts and separate functionality in such a way that each function is responsible for one task.

#### Separating Concers in Binary Project 
Since the main functions starts getting large, we will separate concerns of a binary program.
1. Split program into a main.rs file and lib.rs file and move the program logic to lib.rs
2. As long as the command line parsing logic is small, it can remain in the main function. 
3. When the command line logic starts getting complicated, we will extract it from the main function into other functions or types. 

The main function will be used for 
1. Calling the command line parsing logic with argument values. 
2. Setting up any other configuration
3. Calling a run function in lib.rs
4. Handling the error if run returns an error. 
