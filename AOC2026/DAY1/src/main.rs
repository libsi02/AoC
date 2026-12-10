//https://adventofcode.com/2026/day/1

use std::collections::HashMap;
use std::fs::read_to_string;
//use std::counter::Counter;

fn main() {
    // apro il file e lo leggo in una sola stringa, con un messaggio d'errore casomai non dovesse andare a buon fine
    let contenuto = read_to_string("AOC26_1.txt")
        .expect("impossibile leggere il file");

    //riga di testo -> iterazione di tuple
    let numeri: Vec<u64> = contenuto
        // restituisce un iteratore per ogni riga di testo
        .lines()       
        // tiene le stringhe non vuote ed elimina li spazi                   
        .filter(|riga| !riga.trim().is_empty())
        // trasformo ogni riga in un intero, ignorando gli spazi, converto la stringa in u64, e possibile messaggio d'errore     
        .map(|riga| riga.trim().parse().expect("riga nnon numerica"))
        // raggruppo tutto in un vettore di tuple    
        .collect();    
        
        
    // creo una hashmap, che utilizzerò per trovare i valori richiesti 
    let mut mappa: HashMap<u64, (usize, usize)> = HashMap::new();
    for (i, &n) in numeri.iter().enumerate() {
        // cerco la chiave n nella mappa, se non esiste allora la creo
        let elem = mappa.entry(n).or_insert((i, 0));   
        elem.1 += 1;
    }

    // creo un vettore di tuple partendo dalla mappa
    let mut vec_ordinato: Vec<(u64, usize, usize)> = mappa
        // trasformo la mappa in un iteratore di coppie
        .into_iter()
        // trasformo ogni riga in una tupla (valore, conteggio, prima comparsa)
        .map(|(valore, (prima, conteggio)) | (valore, conteggio, prima))
         // raccolgo tutto nel vettore
        .collect();
    
    // vettore con criterio personalizzato:
    // confronto i conteggi tra b ed a, con b come primo termine e quindi avremo un ordine decrescente
    // se il risultato della prima comparazione è 'equal' allora si controlla chi è comparso prima
    vec_ordinato.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));

    // estraggo i 3 elementi più frequenti, scartando la prima comparsa
    let _top3: Vec<(u64, usize)> = vec_ordinato.iter().take(3).map(|&(v, c, _)| (v, c)).collect();
    // estraggo i 3 elementi meno frequenti, scartando la prima comparsa
    let _bottom3: Vec<(u64, usize)> = vec_ordinato.iter().rev().take(3).map(|&(v, c, _)| (v, c)).collect();

    println!("Top3 = {:?}", _top3);
    println!("Bottom3 = {:?}", _bottom3);

    // scarto il conteggio, rimanendo solamente con i valori
    let top3: Vec<u64> = _top3.iter().map(|&(v, _)|  v).collect();
    let bottom3: Vec<u64> = _bottom3.iter().map(|&(v, _)|  v).collect();

    println!("3 valori più comuni: {:?}", top3);
    println!("3 valori meno comuni: {:?}", bottom3);

    // eseguo il prodotto dei 3 elementi più/meno comuni
    let result_top3: u64 = top3.iter().product();
    let result_bottom3: u64 = bottom3.iter().product();

    // stampo il risultato
    println!("Risultato TOP 3 = {}", result_top3);
    println!("Risultato BOTTOM 3 = {}", result_bottom3);



}
