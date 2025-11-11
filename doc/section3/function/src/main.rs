fn main() {
    println!("Hello, world!");
    // 인수 `5`
    another_function(5);
    print_labeled_measurement(5, 'h');

    let x = five();
    println!("The value of x is: {x}");
}
// 함수, 변수 이름은 snake_case
// 러스트는 함수 위치 고려 X
// 매개변수 `x`의 타입을 반드시 선언해야 함
fn another_function(x: i32) {
    println!("The value of x is: {x}");
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn expression_statement() {
    // 구문 : 동작 수행하고 값을 반환하지 않는 명령
    // 표현식 : 결괏값을 평가

    let y = 6;
    // 위 구문에서 6은 6이라는 값을 평가하는 표현식
    // 표현식은 구문의 일부일 수 있다

    let z = {
        let x = 3;
        x + 1 // 표현식은 세미콜론 사용 X. 만약 세미콜론 추가하면, 표현식은 구문으로 변경되고 값을 반환하지 않게 됨
    };
    // 위처럼 중괄호로 만들어진 새로운 스코프 블록도 표현식
    // 4를 평가하는 코드 블록
    println!("The value of y is: {z}");
}

// 반환되는 값을 명명할 필요는 없지만, 그 값의 타입은 화살표(->) 뒤에 선언되어야 함
fn five() -> i32 {5}
fn plus_one(x: i32) -> i32 {
    x + 1 // 세미콜론 추가하면 표현식이 구문으로 변경되면서 에러가 발생함.
}