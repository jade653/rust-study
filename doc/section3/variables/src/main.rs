fn main() {
    // 가변 변수 <-> 불변 변수
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // 상수
    const _THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

    // 섀도잉 : 새 변수를 이전 변수명과 같은 이름으로 선언. 컴파일러가 두 번째 변수를 보게 됨.
    // 두 번째 변수는 첫 번째 변수를 가려서, 스스로를 다시 가리거나 스코프가 끝날 때까지 변수명의 사용을 가져가버림.
    let y = 5;
    let y = y + 1;
    {
        let y = y * 2;
        println!("The value of y in the inner scope is : {y}");
    }

    println!("The value of y is : {y}");

    // 섀도잉과 mut은 다른 개념.
    // `let` 없이 변수에 값을 재할당하려고 한다면 컴파일 타임 에러 발생. `let`을 사용하면 값을 변형하면서 변형 후에는 불면으로 유지됨.
    // 섀도잉은 `let`을 사용하여 새로운 변수를 만들므로 같은 변수명으로 다른 타입의 값을 저장할 수 있음.
    let spaces = "     ";
    let spaces = spaces.len();
    println!("The value of spaces is : {spaces}");
    // mut의 경우, 변수 타입 바꿀수 없음.
}