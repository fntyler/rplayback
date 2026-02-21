use std::env;

pub fn get_env_var(var_name: String) -> String {
    let env_var = var_name;

    match env::var(env_var) {
        Ok(_) => println!("{env_var} found"),
        Err(e) => println!("Error: {}", e),
    }

    let api_key = env::var(env_var)
        .ok()
        .and_then(|api_key| api_key.parse::<String>().ok())
        .unwrap();

    api_key
}

// read env vars
////let api_key = env::var("API_KEY");
//let env_var = "API_KEY";

//match env::var(env_var) {
//    Ok(_) => println!("{env_var} found"),
//    Err(e) => println!("Error: {}", e),
//}

//let api_key = env::var(env_var)
//    .ok()
//    .and_then(|api_key| api_key.parse::<String>().ok())
//    .unwrap();
//println!("{:?}", api_key);
