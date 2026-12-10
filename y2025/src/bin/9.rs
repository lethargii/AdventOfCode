use std::fs;

fn area_rect(p1 : &(i64, i64), p2 : &(i64, i64)) -> i64{
    return (p1.0-p2.0+1).abs()*(p1.1-p2.1+1).abs();
}

fn main(){
    let contenu = fs::read_to_string("inputs/input9").expect("Le fichier n'a pas pu être lu.");
    let mut coordinates : Vec<(i64, i64)> = Vec::new();
    let mut coordinates_maxi = (0, 0);
    for line in contenu.lines(){
        let vec_coordinates : Vec<i64> = line.split(',').map(|coordinate| coordinate.parse::<i64>().expect("La chaine n'est pas numérique.")).collect();
        coordinates_maxi = (coordinates_maxi.0.max(vec_coordinates[0]), coordinates_maxi.1.max(vec_coordinates[1]));
        coordinates.push((vec_coordinates[0], vec_coordinates[1]));
    }
    let mut coordinates_maxi = (0, 0);
    let mut area_maxi = 0;
    for i in 0..coordinates.len(){
        for j in (i+1)..coordinates.len(){
            let area = area_rect(&coordinates[i], &coordinates[j]);
            if area > area_maxi{
                coordinates_maxi = (i, j);
                area_maxi = area;
            }
        }
    }
    println!("Première partie : {}", area_maxi);

}
