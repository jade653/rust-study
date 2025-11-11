fn main() {
    // 슬라이스 (slice) : collection의 연속된 일련의 요소를 참조하도록 해줌 (통째로 참조 X)
    // 슬라이스는 참조자의 일종으로, 소유권을 갖지 않음

    // 문자열 슬라이스 : String의 일부를 가리키는 참조자
    let s = String::from("hello world");
    let len = s.len();

    let hello = &s[0..5];
    let hello = &s[..5]; // 처음부터: 인덱스 0 생략 가능

    let world = &s[6..11];
    let world = &s[6..len];
    let world = &s[6..]; // 끝까지: 뒤의 값 생략 가능

    // 전체 문자열
    let slice = &s[0..len];
    let slice = &s[..];

}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes(); // 바이트 배열로 변환

    // iter() : 컬렉션의 각 요소 반환. 바이트 배열에 사용할 반복자 (iterator) 생성
    // enumerate() : iter의 각 결괏값을 튜플로 감싸 반환함. 튜플은 (인덱트, 해당 요소의 참조자)로 이루어짐
    for (i, &item) in bytes.iter().enumerate() {
    // `i`는 튜플 요소 중 인덱스에 대응, `&item`은 바이트에 대응됨
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}