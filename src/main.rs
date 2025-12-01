
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, BufRead};
pub enum TestError {
    Contains,
}
pub type TestResult = Result<bool, TestError>;
const DN: i32 = 0;

fn debug(x: String) {
    if DN == 1{
        println!("{}", x);
    }
}

// Text to HashMap functions
fn new_ss_hash_map() -> HashMap<String, String> {
    let x: HashMap<String, String> = HashMap::new();
    x
}
fn text_reader(file_path: &str) -> io::Result<HashMap<String, String>> {

    

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut my_map = new_ss_hash_map();

    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            break; // Exit loop on empty line
        }
        if let Some((key_str, value_str)) = line.split_once(':') {
            my_map.insert(key_str.trim().to_string(), value_str.trim().to_string());
            let debug_add = "Added: ".to_owned() + key_str + " -> " + value_str;
            debug(debug_add);
        } else {
            println!("Invalid format: '{}'. Expected 'key:value'.", line);
        }
        debug(line);

    }
    
     Ok(my_map)

}
fn use_hash_map(x: HashMap<String, String>, mut string: [String; 5]) -> [String; 5] {
    let name = string[1].to_string();
    let y = x.get(&name);

    let string_1 = match y {
        Some(s) => s,
        None => "",
    };

    let string_2 = format!("{}{}{}", string[1], string[2], string_1);
    string[0] = string_2.to_string();
    println!("{}",string[0]);

    string
}

// Validator functions
fn validate(x: &String, string_1: &String, string_2: &String) -> TestResult {
    if !x.contains(string_1) || (!x.contains(string_2)) {
        println!("{} does not contain required atributes {}, {}", x, string_1, string_2);
        return Err(TestError::Contains);
    }
    Ok(true)
}
fn validate_1(x: &String, string_1: &String) -> TestResult {
    if !x.contains(string_1) {
        println!("{} does not contain required atributes {}", x, string_1);
        return Err(TestError::Contains);
    }
    Ok(true)
}
fn out(x: &String, string_1: &String, message: String) {
    println!("{x} contains required atributes {}", string_1);
    println!("______________{}_____________", message);
    
}
fn multi_validation(string: &[String; 5] ) -> String {
    // Validate between 3 choices
    
    println!("{} validation commenced",string[1]);
    
    let mut result: String = "fail".to_string();
    
    if validate(&string[0], &string[1], &string[2]).is_ok() {
        
        if validate_1(&string[0], &string[4]).is_ok() {

            out(&string[0],&string[4],"Validated".to_string());
            result = string[4].to_string();
            
        }else if validate_1(&string[0], &string[3]).is_ok() {
            
            out(&string[0], &string[3], "Validated".to_string());
            result = string[3].to_string();

        } else {
            println!("test fail")
            
        }
    }else {
        println!("test fail")
    }

    
    
    result
}
fn binary_validateion(string: [String; 5]) -> String {
    // validate between 2

    println!("{} validation commenced",string[1]);
    
    let mut result: String = "fail".to_string();

    if validate(&string[0], &string[1], &string[2]).is_ok() {

        if validate_1(&string[0], &string[3]).is_ok() {

            out(&string[0], &string[3], "Validated".to_string());
            result = string[3].to_string();

        } else {

            println!("test fail")
            
        }
    }else {
        println!("test fail")
    }
    
    
    
    result
}
fn validator(map: HashMap<String, String>) -> bool {
// Mode Verification 
    // Credentials to be validated
    let mut string: [String; 5] = ["".to_string(),"mode".to_string(), ":".to_string(),"encrypt".to_string(),"decrypt".to_string()];
    string = use_hash_map(map.clone(), string);
    
    // Validation between 3 options
    let mode = multi_validation(&string);
    
    // Used Veriable
    if mode == "encrypt" {
        println!("{}",mode)
    }else if mode == "decrypt" {
        println!("{}",mode)
    }else{
        println!("Invalid")
    }

// Nonce Verification
    // Credentials to be validated
    let mut s_nonce: [String; 5]    = ["".to_string(),"nonce".to_string(),":".to_string(),"9i9i9i9i9i".to_string(),"".to_string()];
    s_nonce = use_hash_map(map.clone(), s_nonce);
    
    // Validation between 2 options
    let nonce = binary_validateion(s_nonce );

    // Used Veriable
    if nonce == "9i9i9i9i9i" {
        println!("{}",nonce)
    }else{
        println!("Invalid")
    }
// algorith verification
    // Credentials to be validated
    let mut s_algo: [String; 5] = ["algorithm:AES-GCM".to_string(),"algorithm".to_string(),":".to_string(),"AES-GCM".to_string(),"".to_string()];
    s_algo = use_hash_map(map.clone(), s_algo);
    
    // Validation between 2 options
    let algo = binary_validateion(s_algo );

    // Used Veriable
    if &algo == "AES-GCM" {
        println!("{}",algo)
    }else{
        println!("Invalid")
    }


// Key Verification
    // Credentials to be validated
    let mut s_key = ["key:5E6F7G".to_string(),"key".to_string(),":".to_string(),"5E6F7G".to_string(),"".to_string()];
    s_key = use_hash_map(map.clone(), s_key);
    
    // Validation between 2 options
    let key = binary_validateion(s_key);
    let mut key_validity: bool = false;
    let mut validity: bool = false;
    // Used Veriable
    if key == "5E6F7G" {
        println!("{}",key);
        key_validity = true;
    }else{
        println!("Invalid")
    }

    if key_validity == true {
        validity = true;
    }

    validity

}

fn final_function(validity: bool){
    println!("");
    if validity == true {
        println!("++Passed++ Final Validation")
    } else {
        println!("--Failed-- Final Validation")
    }
}

fn main() -> io::Result<()> {
    // Assignes text document values to Hash Map
    let map = text_reader("file_path.txt")?;
    // Validated Hash Map values 
    let validity = validator(map);
    // Executes Final Function
    final_function(validity);


    Ok(())
}