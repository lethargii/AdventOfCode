use std::fs;

struct Graph{
    nodes : Vec<String>,
    edges : Vec<(String, String)>,
}

impl Graph{
    fn new() -> Self{
        Graph { nodes: Vec::new(), edges: Vec::new() }
    }
    fn add_node(&mut self, edge : (String, String)){
        if !self.nodes.contains(&edge.0){
            self.nodes.push(edge.0.clone());
        }
        if !self.nodes.contains(&edge.1){
            self.nodes.push(edge.1.clone());
        }
        self.edges.push(edge);
    }
    fn parcours_chemins(&self, node : &str) -> u64{
        return self.parcours_chemins_rec(String::from(node)).len() as u64;
    }
    fn parcours_chemins_rec(&self, node : String) -> Vec<String>{
        let mut res = Vec::new();
        for i in 0..self.edges.len(){
            if self.edges[i].0 == node{
                if self.edges[i].1 == String::from("out"){
                    res += 1;
                }
                else{
                    res += self.parcours_chemins_rec(self.edges[i].1.clone())
                }
            }
        }
        return res;
    }
}

fn main(){
    let contenu = fs::read_to_string("inputs/input11").expect("Le fichier n'a pas pu être lu.");
    let mut graph = Graph::new();
    for line_raw in contenu.lines(){
        let line : Vec<&str> = line_raw.split(' ').collect();
        let edge = String::from(&line[0][..line[0].len()-1]);
        for i in 1..line.len(){
            graph.add_node((edge.clone(), String::from(line[i])));
        }
    }
    let res = graph.parcours_chemins("you");
    println!("Première partie : {}", res);
    println!("Deuxième partie : {}", res);
}
