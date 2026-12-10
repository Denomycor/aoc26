use std::{collections::HashMap, fmt};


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


impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // write!(f, "({}, {})", self.x, self.y)
        match self {
            Button::App(v) => write!(f, "App {}", v),
            Button::Mul(v) => write!(f, "Mul {}", v),
            Button::Div(v) => write!(f, "Div {}", v),
            Button::Shift(v1, v2) => write!(f, "Shift {} {}", v1, v2),
            Button::Oct => write!(f, "Oct"),
            Button::Bck => write!(f, "Bck"),
            Button::Nop => write!(f, "Nop"),
        }
    }
}


fn main() {
    let but = parse_buttons(INPUT);
    for b in &but {
        println!("{b}");
    }
    let mut r: HashMap<u32, i32> = HashMap::new();
    challenge1(&mut r, &but,0, 0);
    let result = r.keys().sum::<u32>();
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


fn challenge1(results: &mut HashMap<u32, i32>, but: &Vec<Button>, acc: u32, d: u32) {
    if d < 9 {
        let v = results.entry(acc).or_insert(0);
        *v += 1;
        for b in but {
            match b {
                Button::App(v) => challenge1(results, &but, app(acc, *v), d+1),
                Button::Mul(v) => challenge1(results, &but, acc*v, d+1),
                Button::Div(v) => challenge1(results, &but, acc/v, d+1),
                Button::Shift(v1, v2) => challenge1(results, &but, shift(acc,*v1, *v2), d+1),
                Button::Oct => challenge1(results, &but, oct(acc), d+1),
                Button::Bck => challenge1(results, &but, bck(acc), d+1),
                Button::Nop => todo!(),
            };
        }
    }
}


fn shift(acc: u32, v1: u32, v2: u32) -> u32 {
    let mut s = acc.to_string();
    s = s.replace(&v1.to_string(), &v2.to_string());
    s.parse::<u32>().unwrap()
}


fn bck(acc: u32) -> u32{
    if acc < 10 { 
        0 
    } else {
        let s = acc.to_string();
        (s[0..s.len()-1]).parse::<u32>().unwrap()
    }
    
}


fn oct(acc: u32) -> u32 {
    let s: String = format!("{:o}", acc);
    s.parse::<u32>().unwrap()
}


fn app(acc: u32, v: u32) -> u32{
    if acc == 0{
        v
    } else{
        let mut s = acc.to_string();
        s += &v.to_string();
        s.parse::<u32>().unwrap()
    }
}

