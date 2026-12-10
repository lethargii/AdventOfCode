use std::fs;

struct IdCheck{
    input: String,
}

impl IdCheck {
    fn new(input: &str) -> Self{
        Self { input: String::from(input) }
    }

    fn mult_str(&self, id: String, k: usize) -> bool{
        for i in 0..id.len()/k-1{
            if id[k*i..k*(i+1)] != id[k*(i+1)..k*(i+2)]{
                return false;
            }
        }
        return true;
    }

    fn is_invalid_id(&self, id: String, mult: bool) -> bool{
        if !mult {
            if id.len() % 2 == 0{
                if &id[..id.len()/2] == &id[id.len()/2..]{
                    return true;
                }
            }
            return false;
        }
        for i in 1..=id.len()/2{
            if id.len() % i == 0{
                if self.mult_str(id.clone(), i){
                    return true;
                }
            }
        }
        return false;
    }

    fn sum_id(&self, mult: bool) -> u64{
        let mut contenu = fs::read_to_string(&self.input).expect("Le fichier n'a pas pu être lu.");
        contenu.truncate(contenu.len()-1);
        let id_ranges : Vec<&str> = contenu.split(',').collect();
        let mut sum = 0;
        for range in id_ranges.iter(){
            let ranges: Vec<u64> = range.split('-').map(|x| x.parse::<u64>().expect("Pas un entier.")).collect();
            for i in ranges[0]..=ranges[1]{
                let id = i.to_string();
                if self.is_invalid_id(id, mult){
                    sum += i;
                }
            }
        }
        return sum;
    }
}

fn main(){
    let id_check: IdCheck = IdCheck::new("inputs/input2");
    let res = id_check.sum_id(false);
    println!("Première partie : {}", res);
    let res = id_check.sum_id(true);
    println!("Deuxième partie : {}", res);
}
