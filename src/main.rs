use rand::Rng;
use std::collections::HashSet;
use std::io;

// 生成指定范围和数量的不重复随机数，并排序
fn generate_unique_sorted(min: u8, max: u8, count: usize) -> Vec<u8> {
    let mut rng = rand::thread_rng();
    let mut numbers = HashSet::new();

    while numbers.len() < count {
        let num = rng.gen_range(min..=max);
        numbers.insert(num);
    }

    let mut result: Vec<u8> = numbers.into_iter().collect();
    result.sort_unstable();
    result
}

// 生成一注双色球号码 (红球:1-33选6个，蓝球:1-16选1个)
fn generate_double_color_ball() -> (Vec<u8>, u8) {
    let red_balls = generate_unique_sorted(1, 33, 6);
    let blue_ball = rand::thread_rng().gen_range(1..=16);
    (red_balls, blue_ball)
}

// 生成一注大乐透号码 (前区:1-35选5个，后区:1-12选2个)
fn generate_daletou() -> (Vec<u8>, Vec<u8>) {
    let front = generate_unique_sorted(1, 35, 5);
    let back = generate_unique_sorted(1, 12, 2);
    (front, back)
}

// 打印双色球号码
fn print_double_color_ball(index: usize, red_balls: &[u8], blue_ball: u8) {
    print!("第{}注: 红球[", index + 1);
    for (i, &ball) in red_balls.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!("{:02}", ball);
    }
    println!("] 蓝球[ {:02} ]", blue_ball);
}

// 打印大乐透号码
fn print_daletou(index: usize, front: &[u8], back: &[u8]) {
    print!("第{}注: 前区[", index + 1);
    for (i, &num) in front.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!("{:02}", num);
    }

    print!("] 后区[");
    for (i, &num) in back.iter().enumerate() {
        if i > 0 {
            print!(", ");
        }
        print!("{:02}", num);
    }
    println!("]");
}

fn main() {
    random_selection();
}

fn random_selection() {
    println!("===== 彩票机选程序 =====");
    println!("1. 双色球");
    println!("2. 大乐透");

    // 选择彩票类型
    let lottery_type = loop {
        println!("请选择彩票类型(1-2): ");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("无法读取输入");

        match input.trim() {
            "1" => break 1,
            "2" => break 2,
            _ => println!("请输入1或2选择彩票类型！"),
        }
    };

    // 选择注数
    let count = loop {
        println!("请输入需要机选的注数(1-10): ");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("无法读取输入");

        match input.trim().parse::<usize>() {
            Ok(num) if (1..=10).contains(&num) => break num,
            _ => println!("请输入1到10之间的数字！"),
        }
    };

    // 生成并打印结果
    println!("\n===== 机选结果 =====");
    match lottery_type {
        1 => {
            println!("【双色球】");
            for i in 0..count {
                let (red, blue) = generate_double_color_ball();
                print_double_color_ball(i, &red, blue);
            }
        }
        2 => {
            println!("【大乐透】");
            for i in 0..count {
                let (front, back) = generate_daletou();
                print_daletou(i, &front, &back);
            }
        }
        _ => unreachable!(),
    }
    println!("====================");
}
    