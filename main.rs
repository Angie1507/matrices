const NF: usize = 120;
const NC: usize = 120;

struct Matriz {
    nro_filas: usize,
    nro_columnas: usize,
    celdas: [[u64; NC]; NF],
}

impl Matriz {
    fn new(nro_filas: usize, nro_columnas: usize) -> Matriz {
        Matriz {
            nro_filas,
            nro_columnas,
            celdas: [[0; NC]; NF],
        }
    }

    fn obt_nro_filas(&self) -> usize {
        self.nro_filas
    }

    fn obt_nro_columnas(&self) -> usize {
        self.nro_columnas
    }

    fn get_celda(&self, f: usize, c: usize) -> u64 {
        self.celdas[f][c]
    }

    fn set_celda(&mut self, f: usize, c: usize, valor: u64) {
        self.celdas[f][c] = valor;
    }

    fn suma(&self) -> u64 {
        let mut suma = 0;

        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                suma += self.celdas[f][c];
            }
        }

        suma
    }

    fn pares(&self) -> u64 {
        let mut cantidad = 0;

        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                if self.celdas[f][c] % 2 == 0 {
                    cantidad += 1;
                }
            }
        }

        cantidad
    }

    fn promedio(&self) -> u64 {
        self.suma() / (self.nro_filas * self.nro_columnas) as u64
    }

    fn mayor(&self) -> u64 {
        let mut mayor = self.celdas[0][0];

        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                if self.celdas[f][c] > mayor {
                    mayor = self.celdas[f][c];
                }
            }
        }

        mayor
    }

    fn suma_fila(&self, f: usize) -> u64 {
        let mut suma = 0;

        for c in 0..self.nro_columnas {
            suma += self.celdas[f][c];
        }

        suma
    }

    fn suma_col(&self, c: usize) -> u64 {
        let mut suma = 0;

        for f in 0..self.nro_filas {
            suma += self.celdas[f][c];
        }

        suma
    }

    fn busq_lineal(&self, n: u64) -> (usize, usize) {
        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                if self.celdas[f][c] == n {
                    return (f, c);
                }
            }
        }

        (50, 50)
    }

    fn contar_apariciones(&self, n: u64) -> u64 {
        let mut repite = 0;

        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                if self.celdas[f][c] == n {
                    repite += 1;
                }
            }
        }

        repite
    }

    fn ordenamiento_lineal(&mut self) {
        for f in 0..self.nro_filas {
            for c in 0..self.nro_columnas {
                for ff in 0..self.nro_filas {
                    for cc in 0..self.nro_columnas {
                        if self.celdas[ff][cc] < self.celdas[f][c] {
                            let cambio = self.celdas[ff][cc];
                            self.celdas[ff][cc] = self.celdas[f][c];
                            self.celdas[f][c] = cambio;
                        }
                    }
                }
            }
        }
    }

    fn busqueda_bin(&self, n: u64) -> (usize, usize) {
        for f in 0..self.nro_filas {
            let mut izq = 0;
            let mut der = self.nro_columnas - 1;

            while izq <= der {
                let medio = (izq + der) / 2;

                if self.celdas[f][medio] == n {
                    return (f, medio);
                }

                if self.celdas[f][medio] < n {
                    izq = medio + 1;
                } else {
                    if medio == 0 {
                        break;
                    }

                    der = medio - 1;
                }
            }
        }

        (50, 50)
    }

    fn mostrar(&self) {
        println!();

        for f in 0..self.nro_filas {
            print!("  ");
            for _ in 0..self.nro_columnas {
                print!("┌─────────┐");
            }
            println!();

            print!("  ");
            for c in 0..self.nro_columnas {
                print!("│{:^9}│", self.celdas[f][c]);
            }
            println!();

            print!("  ");
            for _ in 0..self.nro_columnas {
                print!("└─────────┘");
            }
            println!();
        }
    }
}

fn main() {
    let mut m = Matriz::new(3, 3);

    m.set_celda(0, 0, 1);
    m.set_celda(0, 1, 2);
    m.set_celda(0, 2, 3);

    m.set_celda(1, 0, 4);
    m.set_celda(1, 1, 5);
    m.set_celda(1, 2, 6);

    m.set_celda(2, 0, 7);
    m.set_celda(2, 1, 8);
    m.set_celda(2, 2, 9);

    m.mostrar();

    println!("Suma = {}", m.suma());
    println!("Pares = {}", m.pares());
    println!("Promedio = {}", m.promedio());
    println!("Mayor = {}", m.mayor());

    let (f, c) = m.busqueda_bin(8);
    println!("8 encontrado en ({}, {})", f, c);
}