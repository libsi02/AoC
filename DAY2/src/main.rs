//https://adventofcode.com/2026/day/2


use std::fs::read_to_string;

fn main() {
    let contenuto = read_to_string("AOC26_2.txt")
        .expect("impossibile leggere il file");

    // SECONDA PARTE
    // prendo dalla stringa in input ogni colore in modo separato,
    let red: String = contenuto.trim().chars().filter(|&c| c == 'r').collect();
    let violet: String = contenuto.trim().chars().filter(|&c| c == 'v').collect();
    let blue: String = contenuto.trim().chars().filter(|&c| c == 'b').collect();
    let green: String = contenuto.trim().chars().filter(|&c| c == 'g').collect();
    let yellow: String = contenuto.trim().chars().filter(|&c| c == 'y').collect();
    let orange: String = contenuto.trim().chars().filter(|&c| c == 'o').collect();

    // unisco in una stringa unica i colori in modo ordinato
    let cont_riordinato = red + &violet + &blue + &green + &yellow + &orange;

    
    // salvo il percorso del robot (dato che il percorso viene ripetuto mi basta una ripetizioe)
    let percorso = "roygbv";
    //print!("{:?}", percorso.find(cont_vec[0])); 

    // pos(isizione) = 0 perché iniziamo da r, che ha indice 0
    let mut pos = 0;
    let mut totale = 0;

    let mut pos_2 = 0;
    let mut totale_2 = 0;

    // utilizzo direttamente la stringa senza renderla un vettore nel ciclo for
    // prendendo solo i caratteri e non gli spazi vuoti

    // PRIMA PARTE
    for n in contenuto.trim().chars() {

        // cerco la lettera (colore) attuale nel percorso e ne ottengo l'indice
        let dest = percorso.find(n).expect("COLORE NON TROVATO");

        // somma algebrica della destinazione - posizione
        let mut passi = (dest + 6 - pos).rem_euclid(6);
        
        // se la somma risulta 0, allora è stato fatto un giro intero, 
        // dato che il robot avanza SEMPRE
        if passi == 0 {
            passi = 6;
        }
        // aggiorno la posizione del robot
        pos=dest;
        // aggiorno la distanza totale
        totale+=passi;
        //println!("Distanza percorsa: {}", totale);
    }

   
    // Ordine Decrescente distanze: r -> v -> b -> g -> y -> o
    // SECONDA PARTE
    for n in cont_riordinato.trim().chars() {

        let dest_2 = percorso.find(n).expect("COLORE NON TROVATO");

        // somma algebrica della destinazione - posizione
        let mut passi_2 = (dest_2 + 6 - pos_2).rem_euclid(6);
        
        if passi_2 == 0 {
            passi_2 = 6;
        }
        pos_2=dest_2;
        totale_2+=passi_2;
    }

    println!("DISTANZA TOTALE  = {}", totale);
    println!("DISTANZA TOTALE OTTIMIZZATA = {}", totale_2);

}
