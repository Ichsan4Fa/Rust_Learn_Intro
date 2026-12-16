use std::io;
use rand::Rng;

fn main() {
    println!("Lets play Rock, Paper, Scissors!");
    let round_max = 3;
    let mut round_count = 0;
    let mut player_score = 0;
    let mut computer_score = 0;

    loop{
    println!("Round {} of {}", round_count + 1, round_max);
    println!("Please enter your choice (rock, paper, or scissors): ");

    let mut user_choice = String::new();
    
    io::stdin()
        .read_line(&mut user_choice)
        .expect("Failed to read line");
    
    let _computer_values = ["rock", "paper", "scissors"];
    let indx = rand::thread_rng().gen_range(0.._computer_values.len());
    let computer_choice = _computer_values[indx];
    
    println!("You chose: {}", user_choice.trim());
    println!("Computer chose: {}", computer_choice);

    match user_choice.trim(){
        "rock" =>{
            match computer_choice {
                "rock" => println!("It's a tie!"),
                "paper" => {
                    println!("You lose! Paper beats rock.");
                    computer_score += 1;
                }
                "scissors" => {
                    println!("You win! Rock beats scissors.");
                    player_score += 1;
                }
                _ => println!("Invalid computer choice."),
            }
        }
        "paper" => {
            match computer_choice {
                "rock" => {
                    println!("You win! Paper beats rock.");
                    player_score += 1;
                }
                "paper" => println!("It's a tie!"),
                "scissors" => {
                    println!("You lose! Scissors beats paper.");
                    computer_score += 1;
                }
                _ => println!("Invalid computer choice."),
            }
        }
        "scissors" => {
            match computer_choice {
                "rock" => {
                    println!("You lose! Rock beats scissors.");
                    computer_score += 1;
                }
                "paper" => {
                    println!("You win! Scissors beats paper.");
                    player_score += 1;
                }
                "scissors" => println!("It's a tie!"),
                _ => println!("Invalid computer choice."),
            }
        }
        _ => println!("Invalid user choice."),
    }
    round_count += 1;
    if round_count == round_max {
        println!("Game over! Final score: You: {}, Computer: {}", player_score, computer_score);
        break;
        }
    }
}
