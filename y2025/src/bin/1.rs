use std::fs;

struct Dial{
    input: String,
    pos: i64,
    count: i64,
}

impl Dial{
    fn new(input: &str) -> Self{
        Self {
            input: String::from(input),
            pos : 50,
            count : 0,
        }
    }
    fn turn(&mut self, offset: i64, dir: i64){
        self.pos += offset * dir;
        self.pos %= 100;
        if self.pos < 0{
            self.pos += 100;
        }
    }

    fn count_zeros(&mut self, offset: i64, offset_dir: i64){
        if offset_dir == 1{
            self.count += (offset + self.pos)/100;
        }
        else if self.pos - offset <= 0{
            if self.pos == 0{
                self.count += offset/100;
            }
            else{
                self.count += (offset - self.pos)/100 + 1;
            }
        }
    }

    fn compute(&mut self){
        let contenu = fs::read_to_string(&self.input).expect("Le fichier n'a pas pu être lu.");
        for line in contenu.lines(){
            let dir_char = &line[0..1];
            let offset = line[1..].parse::<i64>().expect("La chaine n'est pas numérique.");
            let offset_dir: i64;
            match dir_char {
                "R" => offset_dir = 1,
                "L" => offset_dir = -1,
                &_ => offset_dir = 0,
            }
            self.count_zeros(offset, offset_dir);
            self.turn(offset, offset_dir);
        }
    }
}

fn main(){
    let mut dial: Dial = Dial::new("inputs/input1");
    dial.compute();
    println!("Partie 1 : {}", dial.count);
    println!("Partie 2 : {}", dial.count);
}
