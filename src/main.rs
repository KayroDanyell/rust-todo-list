mod Task;

use std::fmt;
use std::fmt::Debug;
use std::io;
fn main() {
    println!("Hello, world!");

    struct Task {
        code : i16 ,
        name: String,
    }
    impl Debug for Task {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("Task")
                .field("code", &self.code)
                .field("name", &self.name)
                .finish()
        }
    }

    let mut tasks: Vec<Task> = Vec::new();
    loop{
        let mut task = Task{code:0,name: String::new()};
        print!("Digite o código da tarefa:\n");
        let mut code = String::new();
        io::stdin().read_line(&mut code).expect("TODO: panic message");
        let int_code:i16 = code.trim().parse().expect("não é um nmumero");
        task.code = int_code;
        
        print!("Digite o nome da tarefa:\n");
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("TODO: panic message");
        task.name = line.trim().to_string();

        if line.trim() == "exit" {
            break;
        }

        tasks.push(task);
        println!("tasks are: {:?}", &tasks);
        
    }

    println!("cabou");

}
