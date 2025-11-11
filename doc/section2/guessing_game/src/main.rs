use std::io;
use rand::Rng; //Rng는 난수 생성기 구현한 메서드들을 정의한 trait
use std::cmp::Ordering; //enum(열거형), variant : Less | Greater | Equal

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    // thread_rng : OS가 seed를 정하고 현재 thread에서만 사용되는 난수 생성기
    // 기본적으로 숫자는 i32로 생각함. 현재 코드의 경우, 밑에서 cpm 함수로 u32인 guess와 비교하므로 같은 타입(u32)으로 secret_number의 타입 추정함.

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // shadowing : 타입 바꾸고 싶을 때 사용되는 기능. 여기서는 string인 'guess' 변수를 u32 타입으로 바꿈.
        // 원래 guess 참조 -> trim 메서드로 처음/끝 공백문자 제거 -> parse 메서드로 타입 바꿔줌
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }

        }
    }
}