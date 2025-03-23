use std::io;//esto es necesario para leer la entrada de la terminal
use std::time::SystemTime;

fn collazt(mut n: u64) -> (u64, u32) {
    let mut max_n: u64 = 0;
    let mut max_iteraciones = 0;
    n += 1;
    for mut numero in 1..n {
        let mut iteraciones: u32 = 0;//esta variable almacena las iteraciones de la funcion
        let num = numero;
        while numero > 1 {
            numero = if numero % 2 == 0 { numero / 2 } else { numero * 3 + 1 };//aqui se aplica la formula
            iteraciones += 1;//n de iteraciones
        }
        if iteraciones > max_iteraciones {
            max_iteraciones = iteraciones;
            max_n = num;
        }
    }

    return (max_n, max_iteraciones);//regresa el máximo de iteraciones y en qué número se produjo
}

fn main() {
    println!("******************************************************************");
    println!("Este programa se basa en la Conjetura de Collatz.");
    println!("Dicha conjetura establece que para cualquier número natural,");
    println!("si suscesivamente se le aplican las siguientes operaciones: ");
    println!("- si es par se lo divide por 2");
    println!("- si es impar se lo multiplica por 3 y se le suma 1");
    println!("siempre terminará en una repetición infinita de la sucesión 4, 2, 1.");
    println!("Se le pedirá que ingrese un número natural.");
    println!("Se calculará el número de iteraciones para el rango de números");
    println!("que va entre 1 y el número que ingresó como tope máximo de ese rango.");
    println!("Luego se encontrará qué número tuvo la mayor cantidad de iteraciones");
    println!("hasta que se llegó al número 1 y se produjo la secuencia infinita");
    println!("******************************************************************");
        println!("Ingrese un número natural como tope de rango:");
        let mut input_line = String::new();//esta variable guardara la entrada
        io::stdin().read_line(&mut input_line).expect("Error al leer entrada");//esto lee la linea
        if let Ok(x) = input_line.trim().parse::<u64>(){//convierte a numero positivo entero
            if x == 1 || x == 2 || x == 4 {
                    println!("Ingresó el número {x}"); //muestra los valores
                    println!("Los números 4, 2, 1 ya producen la secuencia infinita");
            } else {
                if x > 100000000 {
                    println!("ATENCIÓN");
                    println!("Para números mayores a 100.000.000 (cien millones) se");
                    println!("tarda demasiado. Recuerde que por cada cero que agrega");
                    println!("multiplica en forma marcada el tiempo de cómputo.");
                    println!("Si, no obstante, quiere continuar, deshabilite en el código esta restricción,");
                    println!("(si llegó hasta aquí debería saber cómo hacerlo)");
                    println!("busque una silla cómoda, prepárese un café");
                    println!("y vea un capítulo de su serie favorita mientras corre el programa.");    
                } else {
                    let sys_time = SystemTime::now();
                    println!("Calculando... espere...");
                    let coll = collazt(x);//ejecuta la funcion y guarda los valores que regresa
                    println!("Numero con mayor número de iteraciones: {}.", coll.0);//muestra los valores
                    println!("Cantidad de iteraciones antes de la secuencia infinita {}", coll.1);
                    let new_sys_time = SystemTime::now();
                    let difference = new_sys_time.duration_since(sys_time)
                    .expect("Clock may have gone backwards");
                    println!("Duracion del proceso: {:?} segundos", difference.as_secs());
                    }
                }
            }
        else {println!("La entrada no era un numero entero positivo")}//si la entrada no es correcta, se mostrara este mensaje en lugar de lo anterior
        println!()
    
}