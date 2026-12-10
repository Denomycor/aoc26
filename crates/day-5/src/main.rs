
const INPUT: &str = include_str!("../input.txt");


enum Button {
    App(u32),
    Mul(u32),
    Div(u32),
    Shift(u32, u32),
    Oct,
    Bck,
    Nop,
}


fn main() {
    let but = parse_buttons(INPUT);
    let result = challenge1(&but,0, 0);

    println!("Solution 1: {result}");
}


fn is_num(c: char) -> bool {
    match c {
        '0' => true,
        '1' => true,
        '2' => true,
        '3' => true,
        '4' => true,
        '5' => true,
        '6' => true,
        '7' => true,
        '8' => true,
        '9' => true,
        _ => false,
    }
}

fn parse_buttons(s: &str) -> Vec<Button> {
    s.split_whitespace().map(|e| -> Button {
        let mut b = Button::Nop;
        for c in e.chars() {
            if c == '[' {
                continue
            }else if c == 'o'{
                b = Button::Oct;
                break
            }else if c == 'b' {
                b = Button::Bck;
                break
            }else if c == '*' {
                b = Button::Mul(1);
            }else if c == '/' {
                b = Button::Div(1);
            }else if is_num(c) && match b {Button::Nop => true, _ => false} {
                b = Button::App(c.to_digit(10).unwrap());
            }else if is_num(c) && match b {Button::Mul(_) => true, _ => false}{
                b = Button::Mul(c.to_digit(10).unwrap());
                break;
            }else if is_num(c) && match b {Button::Div(_) => true, _ => false}{
                b = Button::Div(c.to_digit(10).unwrap());
                break;
            }else if c == '-' {
                let v = match b { Button::App(i) => i, _ => 0 };
                b = Button::Shift(v, 0);
            }else if is_num(c) && match b {Button::Shift(_, _) => true, _ => false} {
                let (f, _) = match b { Button::Shift(g, h) => (g,h), _ => (0,0)};
                b = Button::Shift(f, c.to_digit(10).unwrap());
                break;
            }
        }
        b
    }).collect()
}


fn challenge1(but: &Vec<Button>, acc: u32, d: u32) -> u32 {
    if d == 3 {
        acc
    }else{
        but.iter().map(|b| -> u32{
            match b {
                Button::App(v) => challenge1(&but, app(acc, *v), d+1),
                Button::Mul(v) => challenge1(&but, acc*v, d+1),
                Button::Div(v) => challenge1(&but, acc/v, d+1),
                Button::Shift(v1, v2) => challenge1(&but, shift(acc,*v1, *v2), d+1),
                Button::Oct => challenge1(&but, oct(acc), d+1),
                Button::Bck => challenge1(&but, bck(acc), d+1),
                Button::Nop => todo!(),
            }
        }).sum()
    }
}


fn shift(acc: u32, v1: u32, v2: u32) -> u32 {
    let mut s = acc.to_string();
    s = s.replace(&v1.to_string(), &v2.to_string());
    s.parse::<u32>().unwrap()
}


fn bck(acc: u32) -> u32{
    let s = acc.to_string();
    (s[0..s.len()-1]).parse::<u32>().unwrap()
}


fn oct(acc: u32) -> u32 {
    let s: String = format!("{:o}", acc);
    s.parse::<u32>().unwrap()
}


fn app(acc: u32, v: u32) -> u32{
    let mut s = acc.to_string();
    s += &v.to_string();
    s.parse::<u32>().unwrap()
}

