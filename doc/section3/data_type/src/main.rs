use std::io;

fn main() {
    //== 스칼라 타입 : 정수, 부동 소수점 숫자, boolean, 문자 ==//
    // 정수 : 부호 있음 (i32), 부호 없음 (u32)
    // isize와 usize는 64-bit or 32-bit 아키텍처에 따라 64/32 bit를 갖게 됨
    // 정수 오버플로우 발생 시
    //   - 디버그 모드에서 컴파일 하는 경우 : 런타임에 panic 발생시키는 검사 포함. panic은 에러가 발생하면서 프로그램이 종료되는 경우
    //   - `--release` 릴리즈 모드로 컴파일 하는 경우 : 정수 오버플로우 검사를 실행파일에 포함 X. 대신 2의 보수 wrapping 수행. 에러로 간주됨.

    // 부동 소수점
    let x = 2.0; // f64 : double-precision
    let y: f32 = 3.0; // f32 : single-precision

    // 수치연산
    // 덧셈
    let sum = 5 + 10;
    // 뺄셈
    let difference = 95.5 - 4.3;
    // 곱셈
    let product = 4 * 30;
    // 나눗셈
    let quotient = 56.7 / 32.2; // 소수로 나누면 값도 소수로 나옴
    let truncated = -5 / 3; // 결괏값은 -1
    // 나머지 연산
    let remainder = 43 % 5;

    // 부울린 : boolean 값은 1 byte
    let t = true;
    let f: bool = false; // 명시적인 타입 어노테이션

    // 문자 타입 : char(기본 알파벳 타입)은 4 byte
    // 문자열 리터럴은 큰따옴표, char 타입은 작은따옴표
    let c = 'z';
    let z: char = 'Z'; // 명시적인 타입 어노테이션
    let heart_eyed_cat = '😻';

    //== 복합 타입 : 튜플, 배열. 여러 값을 하나의 타입으로 묶음 ==//
    // 튜플 tuple : 다양한 타입을 묶음. 고정된 길이 가짐
    let tup = (500, 6.4, 1);
    let (x, y, z) = tup;
    println!("The value of x is: {x}");

    let x: (i32, f64, u8) = (100, 6.4, 1);
    let five_hundred = x.0;
    let six_point_four = x.1;
    let one = x.2;
    println!("The value of x is: {}", x.0);
    // 아무 값도 없는 튜플은 unit이라고 함
    let unit = ();

    // 배열 : 모든 요소가 같은 타입. 고정된 길이 가짐
    // 요소의 개수가 바뀔 필요가 없다는 배열을 사용. (better than heap, vector)
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let b = [3; 5]; //[3, 3, 3, 3, 3]
    // 배열은 스택에 할당될 수 있는 계산 가능한 고정된 크기의 단일 메모리 뭉치
    let first = a[0];
    let second = a[1];
    // 유효하지 않은 배열 요소에 대한 접근
    println!("Please enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];
    // 입력 받은 인덱스가 배열 길이보다 작은지 검사하고
    // 길이 이상이면 panic 일으킴 (런타임 에러)
    // 에러 발생하면 아래 문장 실행하지 않고 프로그램 종료됨
    println!("The value of the element at index {index} is: {element}");
}