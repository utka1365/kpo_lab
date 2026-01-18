pub mod jockey {
    use serde::{Serialize, Deserialize};
    use crate::menu::menu::{clear_cl, getch};
    use crate::models::horse::horse::*;

    #[derive(Clone, Serialize, Deserialize)]
    pub struct Jockey {
        pub name: String,
        pub level: u8,
        pub cnt_exp: u32,
        pub horses: Vec<Horse>,
        pub balance: i32
    }

    impl Jockey {
        pub fn new(name: String) -> Jockey {
            Jockey {
                name,
                level: 1,
                cnt_exp: 0,
                horses: Vec::new(),
                balance: 5000,
            }
        }

        pub fn about(&self) {
            clear_cl();
            println!("имя: {}", self.name);
            println!("уровень: {}", self.level);
            println!("текущее количество опыта: {}", self.cnt_exp);
            println!("количество лошадей: {}", self.horses.len());
            println!("баланс: {}", self.balance);
            getch();
        }

        pub fn show_horses(&self){
            for horse in &self.horses{
                horse.print();
            }
            getch();
        }
        
        pub fn add_horse(&mut self, mut horse: Horse){
            horse.rename();
            self.horses.push(horse);
        }
        
        pub fn level_up(&mut self){
            if self.level < 255 && 
               self.cnt_exp >= 1000 * self.level as u32{
                println!("Новый уровень!");
                self.cnt_exp -= 1000 * self.level as u32;
                self.level += 1;
            }
        }
    }
}