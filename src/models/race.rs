pub mod race {
    use std::time::{Duration, Instant};
    use rand::Rng;
    use serde::{Serialize, Deserialize};
    use crate::menu::menu::Config;
    use crate::models::horse::horse::*;

    // Увеличение вероятности появления соотв. редкости с повышением уровня игрока
    const UNIQUE_K: u16 = 9;
    const RARE_K: u16 = 38;

    // размеры поля, на котором отображается гонка
    //const H_SIZE: usize = 70;
    //const V_SIZE: usize = 10;

    #[derive(Clone, Serialize, Deserialize)]
    pub struct Race {
        pub duration: u8,
        pub endurance: u8,
        pub speed: u8,
        pub prize: i32,
        pub exp: u32,
        pub rarity: Rarity
    }

    impl Race {
        // создание новой лошади со случайными характеристиками
        pub fn new(cfg: &Config, level: u8) -> Result<Race, String> {
            let mut rng = rand::rng();
            let random_num: u16 = rng.random_range(1..=1000);
            let endurance: u8;
            let speed: u8;
            let unique: u16 = level as u16 * UNIQUE_K;
            let rare: u16 = level as u16 * RARE_K;
            let race: Result<Race, String>;
            if random_num > rare
            {
                endurance = rng.random_range(1..=70);
                speed = rng.random_range(1..70);
                race = Ok(Race {
                    duration: cfg.dur * rng.random_range(1..=3),
                    endurance,
                    speed,
                    prize: 100 * (rng.random_range(10..=20) +
                        endurance as i32 + speed as i32),
                    exp: 10 * (rng.random_range(5..=15) +
                        endurance as u32 + speed as u32),
                    rarity: Rarity::Common,
                });
            }
            else if random_num > unique && random_num <= rare
            {
                endurance = rng.random_range(71..=170);
                speed = rng.random_range(71..170);
                race = Ok(Race {
                    duration: cfg.dur * rng.random_range(1..=3),
                    endurance,
                    speed,
                    prize: 100 * (rng.random_range(21..=40) +
                        endurance as i32 + speed as i32),
                    exp: 10 * (rng.random_range(16..=30) +
                        endurance as u32 + speed as u32),
                    rarity: Rarity::Rare,
                });
            }
            else {
                endurance = rng.random_range(171..=220);
                speed = rng.random_range(171..220);
                race = Ok(Race {
                    duration: cfg.dur * rng.random_range(1..=3),
                    endurance,
                    speed,
                    prize: 100 * (rng.random_range(41..=70) +
                        endurance as i32 + speed as i32),
                    exp: 10 * (rng.random_range(31..=60) +
                        endurance as u32 + speed as u32),
                    rarity: Rarity::Unique,
                });
            }
            race
        }

        pub fn print(&self) {
            println!("Продолжительность: {}", self.duration);
            println!("Необходимая выносливость: {}", self.endurance);
            println!("Необходимая скорость: {}", self.speed);
            println!("Призовые: {}", self.prize);
            println!("Опыт: {}", self.exp);
            match self.rarity {
                Rarity::Common => println!("Редкость: обычная"),
                Rarity::Rare => println!("Редкость: редкая"),
                Rarity::Unique => println!("Редкость: уникальная")
            }
        }

        pub fn racing(&self, horse: &Horse, cfg: &Config) -> bool {
            let res: bool;
            let seconds = Duration::from_secs(self.duration as u64);
            let start = Instant::now();
            loop {
                if Instant::now() - start >= seconds {
                    break;
                }
            }
            let penalty: i16 = (
                self.endurance as i16 - horse.endurance as i16 +
                self.speed as i16 - horse.speed as i16) * 5;
            // лошадь победит, если она достаточно сильна

            // лошадь проиграет, если она слишком слаба

            // лошадь имеет средний шанс на победу, 
            // если ее характеристики примерно
            // равны характеристикам гонки
            let chance_of_win: i16 = match cfg.diff.as_str() {
                "middle" => 40 - penalty,
                "hard" => 30 - penalty,
                _ => 50 - penalty
            };
            if chance_of_win >= 100 {
                res = true;
            }
            else if chance_of_win <= 0{
                res = false;
            }
            else{
                let mut rng = rand::rng();
                let necessary_chance = rng.random_range(1..100);
                if chance_of_win < necessary_chance{
                    res = false;
                }
                else {
                    res = true;
                }
            }
            res
        }
    }
/*
    // неигровая лошадь, участвующая в гонке
    struct Bot{
        speed: u8,
        endurance: u8,
        dist: i16
    }

    impl Bot{
        fn new(race: &Race, diff: &String) -> Self{
            let mut rng = rand::rng();
            let speed_diff: u8;
            let endurance_diff: u8;
            match diff.as_str(){
                "easy" => {
                    speed_diff = rng.random_range(0..(race.speed / 5));
                    endurance_diff = rng.random_range(0..(race.endurance / 5));
                },
                "hard" => {
                    speed_diff = rng.random_range(0..(race.speed / 20));
                    endurance_diff = rng.random_range(0..(race.endurance / 20));
                },
                _ => {
                    speed_diff = rng.random_range(0..(race.speed / 10));
                    endurance_diff = rng.random_range(0..(race.endurance / 10));
                },
            }
            Self{
                speed: race.speed - speed_diff,
                endurance: race.endurance - endurance_diff,
                dist: 0
            }
        }
    }

    // структура, содержащая информацию о состоянии гонки и отображающая ее
    pub struct Field{
        field: Vec<Vec<char>>,
        horses: Vec<Bot>,
        barriers: Vec<u16>,
        len: u16
    }

    impl Field{
        pub fn new(cfg: &Config, race: &Race) -> Self{
            let mut field: Vec<Vec<char>> = vec![vec![' '; H_SIZE]; V_SIZE];
            field.push(vec!['_' ; H_SIZE]);

            let mut rng = rand::rng();
            let cnt_horses: u8 = rng.random_range(1..=4);
            let mut horses: Vec<Bot> = Vec::new();
            let mut barriers: Vec<u16> = Vec::new();
            for i in 0..cnt_horses {
                horses.push(Bot::new(race, &cfg.diff));
            }

            let mut cnt_barriers: u8;
            match cfg.diff.as_str() {
                "easy" => cnt_barriers = race.endurance / 5,
                "hard" => cnt_barriers = race.endurance / 5 + race.endurance / 25,
                _ => cnt_barriers = race.endurance / 5 + race.endurance / 50,
            }
            let mut prev_pos = 21;
            for i in 0..cnt_barriers{
                let cur_pos = prev_pos + rng.random_range(4..10);
                prev_pos = cur_pos;
                barriers.push(cur_pos);
            }

            let len: u16 = cnt_barriers as u16 * 10 * cfg.dur as u16 + 50;
            Self{
                field,
                horses,
                barriers,
                len
            }
        }

        fn print(&self){
            for i in 0..30{
                let line: String = self.field[i]
                                       .clone()
                                       .into_iter()
                                       .collect::<String>();
                println!("{line}");
            }
        }

        pub fn racing(&mut self, horse: &Horse, cfg: &Config) -> bool{
            let mut win: bool = false;
            let mut cur_speed = horse.speed;
            let mut cur_endurance = horse.endurance;
            let mut dist_to_finish: u16 = self.len;
            let mut bot_dist_to_finish: Vec<u16> = vec![self.len; self.horses.len()];

            for barrier in self.barriers.iter(){
                if *barrier < 70{
                    self.field[8][*barrier as usize] = '|';
                }
                else{
                    break;
                }
            }

            let mut rng = rand::rng();
            while dist_to_finish != 0{
                if dist_to_finish == 65 {
                    self.field[4][69] = 'f';
                    self.field[5][69] = 'i';
                    self.field[6][69] = 'n';
                    self.field[7][69] = 'i';
                    self.field[8][69] = 's';
                    self.field[9][69] = 'h';
                }

            }
            win
        }
    }*/
}