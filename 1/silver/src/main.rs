struct ClampedInt(i16);

impl ClampedInt {
    fn new() -> Self {
        ClampedInt(50)
    }

    fn add(&mut self, value: u16) -> bool {
        self.0 = (self.0 + value as i16) % 100;

        assert!(self.0 >= 0, "{}", self.0);
        assert!(self.0 <= 99, "{}", self.0);

        self.0 == 0
    }

    fn sub(&mut self, value: u16) -> bool {
        let value = value as i16 % 100;
        if self.0 - value < 0 {
            self.0 = 100 + self.0 - value;
        } else {
            self.0 -= value;
        }

        assert!(self.0 >= 0, "{}", self.0);
        assert!(self.0 <= 99, "{}", self.0);

        self.0 == 0
    }
}

fn main() {
    let text = std::fs::read_to_string("../input.txt").unwrap();

    assert_eq!(
        run(r#"L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
"#),
        3
    );

    println!("{}", run(&text));
}

fn run(text: &str) -> u16 {
    let lines = text.lines();

    let mut dial = ClampedInt::new();

    let mut result = 0;

    for line in lines {
        let mut chars = line.chars();

        let right = match chars.next() {
            Some('R') => true,
            Some('L') => false,
            Some(c) => {
                println!("{}", c);
                unreachable!();
            }
            _ => unreachable!(),
        };

        let amount = chars.collect::<String>().parse().unwrap();

        if right {
            if dial.add(amount) {
                result += 1;
            }
        } else if dial.sub(amount) {
            result += 1;
        }
    }

    result
}
