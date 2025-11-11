fn main() {
    // 변수의 스코프(유효 범위)
    {
        let s = String::from("hello"); // s는 이 지점부터 유효합니다
    } //drop

    // string 문자열 : 변경이 가능함 <-> 문자열 리터럴은 불변성
    let mut s = String::from("hello");
    s.push_str(", world!"); // push_str()로 문자열에 리터럴 추가
    println!("{}", s);

    // 이동 (Move)
    // String은 {포인터(문자열 내용이 들어있는 메모리를 가리킴), 문자열 길이, 메모리 용량}으로 이루어졌으며 스택에 저장됨
    let s1 = String::from("hello");
    let s2 = s1; // s2는 s1과 같은 메무리 구조를 갖게 됨
    // 러서트는 s1이 더 이상 유효하지 않다고 판단(메모리 안정성을 위헤)
    // 기존의 변수를 무효화 하기 때문에 이동(move)이라고 함 (얕은 복사 X)
    // println!("{}, world!", s1); 컴파일 에러

    // clone 메서드 : String의 힙 데이터까지 깊이 복사하고 싶을 때 사용
    let s1 = String::from("hello");
    let s2 = s1.clone(); // 해당 위치에서 무언가 다른 일이 수행될 것을 알려주는 표시이기도 함

    println!("s1 = {}, s2 = {}", s1, s2);

    // 복사 : 정수형 등 컴파일 타임에 크기 고정 타입은 모두 스택에 저장됨
    // Copy 트레이트 : 정수형 처럼 스택에 저장되는 타입에 달아 놓을 수 있는 트레이트
    // 이 트레이트가 구현되어 있다면, 이 타입의 변수는 사용되어도 이동되지 않고 복사되고, 대입 연산 후에도 사용할 수 있음
    // Copy 가능한 타입 목록 : 정수형, bool, 부동 소수점, char, Copy 가능한 타입만으로 구성된 튜플

    // 함수에 변수를 전달하면 대입 연산과 마찬가지로 이동이나 복사가 일어남
    let s = String::from("hello");  // s가 스코프 안으로 들어옵니다

    takes_ownership(s);             // s의 값이 함수로 이동됩니다...
    // ... 따라서 여기서는 더 이상 유효하지 않습니다

    let x = 5;                      // x가 스코프 안으로 들어옵니다

    makes_copy(x);                  // x가 함수로 이동될 것입니다만,
    // i32는 Copy이므로 앞으로 계속 x를 사용해도 좋습니다

    // 소유권은 값을 반환하는 과정에서도 이동함
    let s1 = gives_ownership();         // gives_ownership이 자신의 반환 값을 s1로
    // 이동시킵니다

    let s2 = String::from("hello");     // s2가 스코프 안으로 들어옵니다

    let s3 = takes_and_gives_back(s2);  // s2는 takes_and_gives_back로 이동되는데,
    // 이 함수 또한 자신의 반환 값을 s3로
    // 이동시킵니다

    println!("s1 = {}, s3 = {}", s1, s3);
} // 여기서 s3가 스코프 밖으로 벗어나면서 버려집니다. s2는 이동되어서 아무 일도
// 일어나지 않습니다. s1은 스코프 밖으로 벗어나고 버려집니다.


fn takes_ownership(some_string: String) { // some_string이 스코프 안으로 들어옵니다
    println!("{}", some_string);
} // 여기서 some_string이 스코프 밖으로 벗어나고 `drop`이 호출됩니다.
// 메모리가 해제됩니다.

fn makes_copy(some_integer: i32) { // some_integer가 스코프 안으로 들어옵니다
    println!("{}", some_integer);
} // 여기서 some_integer가 스코프 밖으로 벗어납니다. 별다른 일이 발생하지 않습니다.

fn gives_ownership() -> String {             // gives_ownership은 자신의 반환 값을
    // 자신의 호출자 함수로 이동시킬
    // 것입니다

    let some_string = String::from("yours"); // some_string이 스코프 안으로 들어옵니다

    some_string                              // some_string이 반환되고
    // 호출자 함수 쪽으로
    // 이동합니다
}

// 이 함수는 String을 취하고 같은 것을 반환합니다
fn takes_and_gives_back(a_string: String) -> String { // a_string이 스코프 안으로
    // 들어옵니다

    a_string  // a_string이 반환되고 호출자 함수 쪽으로 이동합니다
}

// 함수에 소유권 이동 없이 값을 사용 할 수 있는 기능 : 참조자 (reference)