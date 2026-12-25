fn main() {
    println!("Welcome to the git init of CAT-QUEST!");
}



/*
*
* Commented code from CAT-GAME for reference:

/* This is a guess game created while following                         */
/* the Rust Book's second chapter                                       */

/* Things got out of hand and now my family likes playing this game...  */
/* So now it is on GitHub and I will keep extending it when I can to    */
/* learn more Rust!                                                     */

/* be able to name the cat
* after that, anytime the cat is referenced, you input the cat's name */

use std::io;
use std::time::Duration;
use std::thread;
//use std::process;
use rand;

fn inf_wait() {
    loop {
        thread::park();
    }
}

fn print_intro() {
    println!(r#"
      |\__/,|   (`\
    _.|o o  |_   ) )
  -(((---(((--------
    YOU SEE A CAT!
                "#);
}

fn print_bad(test_name : String) {
    println!(r#"
      |\      _,,,---,,_
     /,`.-'`'    -.  ;-;;,_
     |,--  ) )-,_. ,\ (  `'-'
    '---''(_/--'  `-'\_)
      YOU KILLED {test_name}!
                      "#);
}

fn print_spont_dead() {
    println!(r#"
      |\      _,,,---,,_
     /,`.-'`'    -.  ;-;;,_
     |,--  ) )-,_. ,\ (  `'-'
    '---''(_/--'  `-'\_)
      THE CAT SPONTANEOUSLY DIED!!!
                      "#);
}

fn print_good(test_name : String) {
    println!(r#"
     _._     _,-'""`-._
    (,-.`._,'(       |\`-/|
        `-.-' \ )-`( , o o)
              `-    \`_`"'-
       {test_name} APPROACHES!
                 "#);
}

fn naming() -> String {
    loop {
        let mut test_name = String::new();
        io::stdin()
            .read_line(&mut test_name)
            .unwrap();
        test_name = test_name.trim().to_string();
        if test_name != "" {
            return test_name;
        } else {
            println!("You entered nothing, try again.");
            println!("Enter a name for the cat:");
        }
    }
}

/* prompt the user for one more message, if 99, go again, if not, leave. */
fn close_or_try_again() {
    println!("\nPress ctrl c to close");
    println!("Or, enter 99 to play again!");
    println!("==========================================\n");
    loop {
        let mut retryguess = String::new();
        io::stdin()
            .read_line(&mut retryguess)
            .unwrap();
        retryguess = retryguess.trim().to_string();
        if retryguess == "99" {
            main();
        }
    }
}

fn spont_dead(num : u8) {
    if num == 4 {
        print_spont_dead();
        close_or_try_again();
    }
}

fn wait(milli_time : u64) {
    thread::sleep(Duration::from_millis(milli_time)); //1.5 seconds
}


fn main() {

    let answerint = rand::random_range(1..10);
    // I know ispont_dead is technically not super useful, but if I ever need to utilize the
    // random values per step it will prove invaluable
    let mut ispont_dead: u8 = rand::random_range(1..50);
    // let mut name = ""; could be useful if string testing ends up being needed.


    println!("\n==========================================");
    print_intro();
    println!("Enter a name for the cat:");

    let name = naming();

    println!("\nYou chose the name: {name}\n");
    wait(1500);

    spont_dead(ispont_dead);

    println!("Guess the number! (1-10)");
    println!("You get 3 guesses, so choose wisely.");
    println!("Please input your guess.\nTo quit, guess 99.\n");

    let answer = answerint.to_string();
    let mut guess_count = 0;

    loop { /* main loop, takes user input and checks equal */
        let mut guess       = String::new();
        io::stdin()
            .read_line(&mut guess)
            .unwrap();
        guess = guess.trim().to_string();

        guess_count += 1;
        println!("You entered: {guess}");

        ispont_dead = rand::random_range(1..50);
        spont_dead(ispont_dead);

        if guess == "99" {
            println!("Exiting...");
            println!("Press ctrl c to close");
            println!("==========================================\n");
            inf_wait();
        } else if guess == answer {
            println!("\nYou guessed CORRECTLY!\nYou win!");
            print_good(name.to_string());
            close_or_try_again();
        } else if guess_count > 2 {
            println!("\nYou ran out of guesses!\nYou lose!");
            print_bad(name.to_string());
            close_or_try_again();
        } else {
            ispont_dead = rand::random_range(1..50);
            spont_dead(ispont_dead);
            println!("You guessed wrong... try again.");
        }
    }
}
*
*/
