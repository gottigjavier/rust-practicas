use std::io;//esto es necesario para leer la entrada de la terminal

fn collazt(mut n: u32) -> (usize, Vec<u32>) {
    let mut iteraciones: Vec<u32> = Vec::new();//esta variable almacena las iteraciones de la funcion
    println!("Collazt. Parametro inicial: {n}");
    while n > 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };//aqui se aplica la formula
        iteraciones.push(n);//esta funcion introduce el valor de n en las iteraciones
    }
    return (iteraciones.len(), iteraciones);//regresa la cantidad de pasos y las iteraciones
}

fn main() {
    println!("******************************************************************");
    println!("Este programa se basa en la Conjetura de Collatz.");
    println!("Dicha conjetura establece que para cualquier número natural,");
    println!("si suscesivamente le aplicamos las siguientes operaciones: ");
    println!("- si es par lo dividimos por 2");
    println!("- si es impar lo multiplicamos por 3 y le sumamos 1");
    println!("siempre terminaremos en una repetición infinita de la sucesión 4, 2, 1.");
    println!("Se calculará el número de iteraciones y");
    println!("una lista con la secuencia de resultados de cada iteración.");
    println!("******************************************************************");
        println!("Ingrese un numero entero positivo:");
        let mut input_line = String::new();//esta variable guardara la entrada
        io::stdin().read_line(&mut input_line).expect("Error al leer entrada");//esto lee la linea
        if let Ok(x) = input_line.trim().parse::<u32>(){//convierte a numero positivo entero
            let coll = collazt(x);//ejecuta la funcion y guarda los valores que regresa
            println!("Numero de iteraciones: {}.", coll.0);//muestra los valores
            println!("Secuencia: {:?}", coll.1);
            }
        else {println!("La entrada no era un numero entero positivo")}//si la entrada no es correcta, se mostrara este mensaje en lugar de lo anterior
        println!()
    
}
