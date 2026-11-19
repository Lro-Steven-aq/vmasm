use log::{error, info};

use crate::instruction::Instruction;



pub trait Parser {
    fn parse(input: String) -> Vec<Instruction>;
}

pub struct DefaultParser {
    source: String
}


impl Parser for DefaultParser {
    fn parse(input: String) -> Vec<Instruction> {
        let mut result = Vec::<Instruction>::new();
        for i in input.split("\n") {
            let line = i.split(" ").collect::<Vec<&str>>();
            let command = match line.get(0) {
                Some(v) => v,
                None => "",
            };
            result.push(parse_one_line(i));
        }

        result
    }

}


fn fail(msg: &str) {
    error!("Error to parse this: {msg}");
    panic!()
}

fn parse_one_line(command: &str) -> Instruction {
    match command {
        "none" | "nope" | "null" => Instruction::NONE,
        "move" | "mov" => Instruction::MOVE(())
    }
}