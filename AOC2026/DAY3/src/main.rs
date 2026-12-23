use std::fs::read_to_string;

fn read_lines(filename: &str) -> Vec<Vec<char>> {
        read_to_string(filename)
        .expect("IMPOSSIBILE LEGGERE IL FILE")
        .lines()
        .map(|riga| riga.trim())              
        .filter(|riga| !riga.is_empty())      
        .map(|riga| riga.chars().collect())
        .collect()
}

fn main() {

    let contenuto = read_lines("AOC26_3.txt");

    // numero di righe dell'input
    let righe = contenuto.len();
    // numero di colonne dell'input
    let colonne = contenuto[0].len();
    // numero di quadrati
    let mut quadrati= 0;
    // numero di cerchi
    let mut cerchi= 0;


    for r in 0..righe {
        for c in 0..colonne {

            // variabile di distanza tra gli alberi
            let mut dis = 1;

            //finché sono all'interno delle righe e colonne
            while r + dis < righe && c + dis < colonne {
                // PRIMA PARTE
                // se tutti gli angoli contengono un albero, abbiamo un quadrato
                if contenuto[r][c] == '#' &&contenuto[r][c+dis] == '#' && contenuto[r+dis][c] == '#' && contenuto[r+dis][c+dis] == '#' {
                    quadrati+=1;
                }

                // cerco i cerchi ad ogni distanza
                for offset in 1..dis {
                    // SECONDA PARTE
                    if contenuto[r][c+offset] == '#' && contenuto[r+offset][c+dis] == '#' && contenuto[r+dis-offset][c] == '#' && contenuto[r+dis][c+dis-offset] == '#' {
                        cerchi+=1;
                    }
                }
                // aumentiamo la distanza successiva
                dis+=1;
            }
        }
    }

    println!("NUMERO DI QUADRATI + CERCHI  = {}", quadrati+cerchi);
    println!("NUMERO DI QUADRATI = {}", quadrati);
    println!("NUMERO DI CERCHI = {}", cerchi);

}