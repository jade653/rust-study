# 2장 추리 게임

- parse() 함수 : string slice를 다른 타입으로 parsing(분석/변환), 변환되는 type 명시를 해주어야 함.
<br>
`let four: u32 = "4".parse().unwrap();`<br>
`let four = "4".parse::<u32>();`<br>
https://doc.rust-lang.org/std/primitive.str.html#method.parse