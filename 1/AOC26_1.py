'https://adventofcode.com/2026/day/1'

import numpy as np
from collections import Counter

#apro il file di testo, in sola lettura, in utf-8
with open("txt1.txt", "r", encoding="utf-8") as file:
    #trasformo ogni riga non vuota del file di testo in un elemento di array
    numeri = np.array([int(riga) for riga in file if riga.strip()])
    
#print(numeri)       #stampo l'array
#print(len(numeri))  #lunghezza dell'array

count = Counter(numeri.tolist())    #array 1d -> lista bidimensionale  

comuni = count.most_common(3)           #3 valori più comuni
rari = count.most_common()[:-4:-1]      #3 valori meno comuni

print("Most common 3 =",comuni)
print("Least common 3 =",rari)

n = len(comuni)
m = len(rari)

top3 = [top3 for top3, n in comuni]     #lista bidimensionale -> array 1d
                                        #con solo i valori, senza salvare il conteggio

bottom3 = [bottom3 for bottom3, m in rari]  #stesso funzionamento di top3

print("top3 =",top3)
print("bottom3 =",bottom3)

result = top3[0]*top3[1]*top3[2]            
result2 = bottom3[0]*bottom3[1]*bottom3[2]

print("Result top3 =",result)
print("Result bottom3 =",result2)