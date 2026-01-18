pub mod horse {
    use crate::models::jockey::jockey::*;
    use crate::menu::menu::input;
    use rand::{seq::SliceRandom, seq::IndexedRandom, Rng};
    use serde::{Serialize, Deserialize};

    // Увеличение вероятности появления соотв. редкости с повышением уровня игрока
    const UNIQUE_K: u16 = 9;
    const RARE_K: u16 = 38;
    
    #[derive(Clone, PartialEq, Serialize, Deserialize)]
    enum Bonuses {
        // больше опыта
        Exp(f32),
        // больше золота
        Gold(f32),
        // дополнительная энергия за уход
        AddEnergy(f32),
        // восстановление энергии при победе
        RestEnergy,
    }

    #[derive(Clone, Serialize, Deserialize)]
    enum Colors {
        Red,
        Black,
        Bay,
        Grey
    }

    #[derive(Clone, Serialize, Deserialize)]
    pub enum Rarity {
        Common,
        Rare,
        Unique
    }

    #[derive(Clone, Serialize, Deserialize)]
    struct Stall {
        level: u8,
        condition: u8
    }

    #[derive(Clone, Serialize, Deserialize)]
    pub struct Horse {
        pub name: String,
        bonus: Bonuses,
        pub endurance: u8,
        pub speed: u8,
        color: Colors,
        rarity: Rarity,
        pub cost: u32,
        pub energy: u8,
        stall: Stall
    }

    impl Horse {
        // выбор бонуса для лошади в зависимости от редкости
        fn approp_bonus(rarity: &Rarity) -> Bonuses{
            let mut rng = rand::rng();
            let bonus: Bonuses = match rarity{
                Rarity::Common => {
                    let mut bonuses: Vec<Bonuses> = vec![
                        Bonuses::Gold(0.2),
                        Bonuses::Exp(0.2),
                        Bonuses::AddEnergy(0.2),
                        Bonuses::RestEnergy,
                    ];
                    bonuses.shuffle(&mut rng);
                    bonuses.choose(&mut rng).unwrap().clone()
                },
                Rarity::Rare => {
                    let mut bonuses: Vec<Bonuses> = vec![
                        Bonuses::Gold(0.4),
                        Bonuses::Exp(0.4),
                        Bonuses::AddEnergy(0.4),
                        Bonuses::RestEnergy,
                    ];
                    bonuses.shuffle(&mut rng);
                    bonuses.choose(&mut rng).unwrap().clone()
                },
                Rarity::Unique => {
                    let mut bonuses: Vec<Bonuses> = vec![
                        Bonuses::Gold(0.7),
                        Bonuses::Exp(0.7),
                        Bonuses::AddEnergy(0.7),
                        Bonuses::RestEnergy,
                    ];
                    bonuses.shuffle(&mut rng);
                    bonuses.choose(&mut rng).unwrap().clone()
                },
            };
            bonus
        }

        // создание объекта Horse
        pub fn new(level: u8) -> Horse {
            let endurance: u8;
            let speed: u8;
            let cost: u32;
            let rarity: Rarity;
            let color: Colors;

            let mut rng = rand::rng();
            let random_num = rng.random_range(1..=1000);
            let unique: u16 = level as u16 * UNIQUE_K;
            let rare: u16 = level as u16 * RARE_K;
            if random_num > rare
            {
                rarity = Rarity::Common;
                endurance = rng.random_range(1..=20);
                speed = rng.random_range(1..=20);
                cost = rng.random_range(1000..=3000);
            }
            else if random_num > unique && random_num <= rare
            {
                rarity = Rarity::Rare;
                endurance = rng.random_range(31..=50);
                speed = rng.random_range(31..=50);
                cost = rng.random_range(3001..=5000);
            }
            else {
                rarity = Rarity::Unique;
                endurance = rng.random_range(71..=80);
                speed = rng.random_range(71..=80);
                cost = rng.random_range(5001..=7000);
            }
            let mut colors: Vec<Colors> = vec![Colors::Red, Colors::Black, Colors::Grey, Colors::Bay];
            colors.shuffle(&mut rng);
            match colors.choose(&mut rng).expect("Ошибка при генерации объекта Horse") {
                Colors::Red => color = Colors::Red,
                Colors::Bay => color = Colors::Bay,
                Colors::Grey => color = Colors::Grey,
                Colors::Black => color = Colors::Black
            }
            Horse {
                name: "horse".to_string(),
                bonus: Self::approp_bonus(&rarity),
                endurance,
                speed,
                color,
                rarity,
                cost,
                energy: 100,
                stall: Stall { level: 1, condition: 100 }
            }
        }

        pub fn custom_new() -> Horse{
            let name = input().unwrap();
            println!("Введите значение выносливости(от 0 до 255)");
            let endurance: u8;
            loop{
                let value = input().unwrap().parse::<u8>();
                match value{
                    Ok(v) => {
                        endurance = v;
                        break;
                    },
                    Err(_) => println!("Попробуйте еще раз."),
                }
            }
            println!("Введите значение выносливости(от 0 до 255)");
            let speed: u8;
            loop{
                let value = input().unwrap().parse::<u8>();
                match value{
                    Ok(v) => {
                        speed = v;
                        break;
                    },
                    Err(_) => println!("Попробуйте еще раз."),
                }
            }
            println!("Выберите цвет");
            println!("1.Рыжая");
            println!("2.Гнедая");
            println!("3.Вороная");
            println!("4.Серая");
            let color: Colors;
            loop{
                let choice = input().unwrap();
                match choice.as_str(){
                    "1" => color = Colors::Red,
                    "2" => color = Colors::Bay,
                    "3" => color = Colors::Black,
                    "4" => color = Colors::Grey,
                    _ => {
                        println!("Попробуйте еще раз");
                        continue;
                    },
                }
                break;
            }
            println!("Выберите редкость");
            println!("1.Обычная");
            println!("2.Редкая");
            println!("3.Уникальная");
            let rarity: Rarity;
            let k: f32;
            loop{
                let choice = input().unwrap();
                match choice.as_str(){
                    "1" => {
                        rarity = Rarity::Common;
                        k = 0.2;
                    },
                    "2" => {
                        rarity = Rarity::Rare;
                        k = 0.4;
                    },
                    "3" => {
                        rarity = Rarity::Unique;
                        k = 0.7;
                    },
                    _ => {
                        println!("Попробуйте еще раз");
                        continue;
                    },
                }
                break;
            }
            println!("Выберите бонус");
            println!("1.Больше золота");
            println!("2.Больше опыта");
            println!("3.Больше энергии за уход");
            println!("4.Восстановление энергии при победе");
            let bonus: Bonuses;
            loop{
                let choice = input().unwrap();
                match choice.as_str(){
                    "1" => bonus = Bonuses::Gold(k),
                    "2" => bonus = Bonuses::Exp(k),
                    "3" => bonus = Bonuses::AddEnergy(k),
                    "4" => bonus = Bonuses::RestEnergy,
                    _ => {
                        println!("Попробуйте еще раз");
                        continue;
                    },
                }
                break;
            }
            let cost = (speed+endurance) as u32 * (100.0 * (k + 0.3)) as u32;
            Horse{
                name,
                bonus,
                endurance,
                speed,
                color,
                rarity,
                cost,
                energy: 100,
                stall: Stall{level: 1, condition: 100}
            }
        }

        // вывод информации о лошади
        pub fn print(&self) {
            println!();
            println!("имя: {}", self.name);
            self.print_bonus();
            println!("выносливость: {}", self.endurance);
            println!("скорость: {}", self.speed);
            match self.color {
                Colors::Red => println!("цвет: рыжая"),
                Colors::Bay => println!("цвет: гнедая"),
                Colors::Black => println!("цвет: вороная"),
                Colors::Grey => println!("цвет: серая")
            }
            match self.rarity {
                Rarity::Common => println!("редкость: обычная"),
                Rarity::Rare => println!("редкость: редкая"),
                Rarity::Unique => println!("редкость: уникальная"),
            }
            println!("стоимость: {}", self.cost);
            println!("энергия: {}", self.energy);
            println!("уровень стойла: {}", self.stall.level);
            println!("состояние стойла: {}", self.stall.condition);
            print!("\n");
        }

        pub fn print_bonus(&self){
            match self.bonus{
                Bonuses::Gold(k) => println!(
                    "При победе этой лошади в гонке вы получаете на {}% больше золота",
                    100.0*k),
                Bonuses::Exp(k) => println!(
                    "При взаимодействии с этой лошадью вы получаете на {}% больше опыта",
                    100.0*k),
                Bonuses::AddEnergy(k) => println!(
                    "При взаимойдествии эта лошадь восстанавливает на {}% больше энергии",
                    100.0*k
                ),
                Bonuses::RestEnergy => println!(
                    "При победе эта лошадь полностью восстанавливает энергию"
                ),
            }
        }
        //

        // работа с бонусами
        pub fn exp_k(&self) -> f32{
            match self.bonus{
                Bonuses::Exp(k) => 1.0 + k,
                _ => 1.0,
            }
        }

        pub fn gold_k(&self) -> f32{
            match self.bonus{
                Bonuses::Gold(k) => 1.0 + k,
                _ => 1.0,
            }
        }

        fn energy_k(&self) -> f32{
            match self.bonus{
                Bonuses::AddEnergy(k) => 1.0 + k,
                _ => 1.0,
            }
        }

        pub fn rest_energy(&mut self){
            if self.bonus == Bonuses::RestEnergy{
                self.energy = 100;
            }
        }
        //

        // различные действия с лошадью
        pub fn drink(&mut self, jock: &Jockey) -> i32 {
            if self.stall.condition == 0{
                println!("Сначала уберите стойло лошади.");
                return 0;
            }
            else if jock.balance < 50 {
                println!("Недостаточно средств.");
                return 0;
            }
            self.energy += (self.energy_k() * (5 + self.stall.level / 10) as f32) as u8;
            let cost: i32;
            cost = 50;
            if self.energy > 100 {
                self.energy = 100;
            }
            self.stall.condition -= 1;
            -cost
        }

        pub fn feed(&mut self, jock: &Jockey) -> i32 {
            if self.stall.condition < 5{
                println!("Сначала уберите стойло лошади.");
                return 0;
            }
            let cost: i32;
            match self.rarity {
                Rarity::Common => cost = 200,
                Rarity::Rare => cost = 500,
                Rarity::Unique => cost = 1000
            }
            if cost > jock.balance {
                println!("Недостаточно средств");
                return 0;
            }
            self.energy += (self.energy_k() * (20 + self.stall.level / 5) as f32) as u8;
            self.energy += 20 + 2 * self.stall.level;
            if self.energy > 100 {
                self.energy = 100;
            }
            self.stall.condition -= 5;
            -cost
        }

        pub fn train(&mut self) {
            if self.energy < 50 {
                println!("лошадь еще не отдохнула");
                return;
            }
            else if self.stall.condition < 10{
                println!("Сначала уберите стойло лошади.");
                return;
            }
            let mut rng = rand::rng();
            self.energy -= 50;
            let endurance_dif: u8 = rng.random_range(1..=3);
            let speed_dif: u8 = rng.random_range(1..=3);
            self.cost += rng.random_range(50..=100) *
                (speed_dif + endurance_dif) as u32;
            self.endurance += endurance_dif;
            self.speed += speed_dif;
            self.stall.condition -= 10;
        }

        pub fn clean_stall(&mut self, jock: &Jockey) -> i32 {
            let cost: i32;
            let points: u8 = (jock.balance / 10) as u8;
            if points > 100 - self.stall.condition {
                self.stall.condition = 100;
                cost = (100 - self.stall.condition as i32) * 10;
            } else {
                self.stall.condition += points;
                cost = (points as i32) * 10;
            }
            cost
        }

        pub fn upgrade_stall(&mut self, jock: &Jockey) -> i32 {
            let cost: i32;
            if self.stall.level == 100{
                println!("Достигнут максимальный уровень");
                cost = 0;
            }
            else if jock.balance < 100 * 2<<self.stall.level{
                println!("Недостаточно средств");
                cost = 0;
            }
            else{
                self.stall.level += 1;
                cost = 100 * 2<<self.stall.level;
            }
            cost
        }

        pub fn rename(&mut self){
            println!("Введите имя вашей лошади.");
            let new_name: String = input().unwrap();
            self.name = new_name;
        }

        pub fn sell(&self) -> i32{
            let profit: i32 = self.cost as i32;
            profit
        }
        //
    }
}