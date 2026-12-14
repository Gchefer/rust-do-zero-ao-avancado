//funcoes

// +, -, *, /

// quando ela e privada o programa consegue apenas visualizar neste arquivo
fn soma(n1: i32, n2: i32)-> i32{
    let soma: i32 =n1 + n2;
    // pode ser bem menos verboso como
    // n1+n2  
    soma
}
fn soma_dobrado(n1: i32, n2: i32) -> i32 {
    n1 = n1*2;
    n2 = n2*2;
}
fn bom_dia(name: &str, lastName: &str) {
    println!("Olá {}, {} bom dia", name, sobrenome);
}
// quando ela e publica pelo inicio pub podendo ser acessada de qualquer lugar do projeto
pub fn principal () {
    let name: &str = "Gustavo";
    let lastName: &str ="Chefer";
    bom_dia(name, lastName); 

    //chamar soma
    let n1: i32 = 20;
    let n2: i32 = 30;
    let resultado: i32 = soma(n1, n2);
    println!("A soma do numero {} com {} é {}", n1, n2, soma);
}
