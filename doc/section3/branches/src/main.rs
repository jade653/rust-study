// 제어 흐름문

fn main() {
    let number = 7;

    // 조건식이 반드시 bool 이어야 함
    // boolean 아닌 값을 boolean 타입으로 자동 변환하지 않음 (number!=0 이더라도 참으로 보지 않음)
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    // 조건식은 bool 이어야 함
    if number != 0 {
        println!("number was something other than zero");
    }

    // else if 조합
    let number = 6;

    // 처음으로 true인 조건의 본문만 실행, 나머지는 검사도 안 함
    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }

    // let 구문에서 if 사용, if는 표현식(결과값 반환)이기 때문에 가능
    let condition = true;
    let number = if condition { 5 } else { 6 }; // else { "six" }; -> 컴파일 에러
    // if와 else 갈래 값의 타입이 호환되어야 함

    // loop
    let mut count = 0;
    // break와 continue는 해당 지점의 바로 바깥쪽 루프에 적용됨
    // 루프 라벨을 명시하면 라벨이 적인 루프에 적용됨, 루프 라벨은 반드시 작은 따옴표로 시작해야 함
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");

    // while : loop, if, else, break 구조보다 더 깔끔하게 만들어줌
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");

    // while문 사용하여 배열 요소 출력
    let a = [10, 20, 30, 40, 50];
    let mut index = 0;

    while index < 5 {
        println!("the value is: {}", a[index]);

        index += 1;
    }

    // 조건식을 이용한 while문 접근 방식은 에러 발생 쉬움, 컴파일러가 매 반복 회차마다 인덱스가 범위 안에 있는지 수행하므로 느려짐
    // for : 더 간편한 대안
    // 코드 안전성 강화, 배열 길이 변경으로 인한 버그 가능성 제거
    for element in a {
        println!("the value is: {element}");
    }

    for number in (1..4).rev() { // `rev` 메서드는 범위 값을 역순으로 만들어줌
        println!("{number}!");
    }
    println!("LIFTOFF!!!");


}
