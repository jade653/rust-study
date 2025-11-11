fn main() {
    // 참조자 (reference) : 해당 주소에 저장된 데이터에 접근할 수 있도록 해주는 주솟값에 해당하는, 포인터와 같은 것
    // 참조자는 살아있는 동안 특정 타입에 대한 유효한 값을 가리킴을 보장해 줌
    // `&`는 참조자를 나타내고, 어떤 값의 소유권을 가져오지 않고 해당 값을 참조할 수 있도록 해줌
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // 대여 (borrow), 소유권은 넘기지 않음
    println!("The length of '{}' is {}.", s1, len);

    // 가변 참조자 : 빌린 값을 수정할 수 있음
    let mut s = String::from("mutable");
    change(&mut s);

    // 두 개 이상의 가변 참조자 생성은 안됨 : 컴파일 타임에 데이터 경합 (data race) 방지
    // 스코프로 회피
    {
        let r1 = &mut s;
        r1.push_str(" in scope");
        println!("r1 : {}", r1);
    }
    let r2 = &mut s;
    r2.push_str(", out of scope");
    println!("r2 : {}", r2);

    // 댕글링 포인터 (dangling pointer) : 어떤 메모리를 가리키는 포인터가 남아있는 상황에서 일부 메모리를 해제해버림으로써,
    // 다른 개체가 할당 받았을지도 모르는 메모리를 참조하게 된 포인터
    // 러스트에서는 참조자가 스코프를 벗어나기 전에 데이터가 먼저 스코프를 벗어나는지 컴파일러에서 확인하기 때문에 당글링 참조 생성되지 않도록 보장함
    let reference_to_nothing = dangle();

}

fn calculate_length(s: &String) -> usize { // s는 String의 참조자입니다
    s.len()
    // some_string.push_str(", world"); // 참조자는 참조하는 것을 수정할 수 없음
} // 여기서 s가 스코프 밖으로 벗어납니다. 하지만 참조하는 것을 소유하고 있진 않으므로,
// 버려지지는 않습니다.

fn change(some_string: &mut String) {
    some_string.push_str(" change");
}

fn dangle() -> String { // dangle은 원래 String의 참조자를 반환함. 컴파일 에러 해결을 위해 String 반환으로 수정함

    let s = String::from("hello"); // s는 새로운 String입니다

    // &s // String s의 참조자를 반환합니다
    // 이런 경우에는 String을 직접 반환해야 함
    s // 코드 정상 작동
} // 여기서 s는 스코프 밖으로 벗어나고 버려집니다. 해당 메모리는 해제됩니다.
// 유효하지 않은 String을 가리키는 참조자를 반환하는 행위이기 때문에 에러 발생