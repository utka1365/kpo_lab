pub mod logic{
    use std::fs::{read_to_string, File};
    use std::io::{Error, Write};
    use std::time::{Duration, Instant};
    use std::thread;
    use serde::{Serialize, Deserialize};
    use getch_rs::Key;
    use crate::models::{jockey::jockey::*, horse::horse::*, race::race::*};
    use crate::menu::menu::{Config, input, clear_cl, getch};

    enum RaceResult{
        Win,
        Lose,
        Skip,
        Wait
    }

    // обертка для основных объектов игры
    struct Game{
        jock: Jockey,
        new_horse: Option<Horse>,
        curr_race: Option<Race>,
        race_state: RaceResult,
        last_time: Instant
    }

    impl Game {
        fn new(
            jock: Jockey,
            new_horse: Option<Horse>,
            curr_race: Option<Race>,
            race_state: RaceResult,
            last_time: Instant
        ) -> Self{
            Game{jock, new_horse, curr_race, race_state, last_time}
        }

        fn game(mut self, cfg: &Config){
            loop {
                clear_cl();
                // автосохранение
                if Instant::now() - self.last_time == Duration::from_secs(1800u64){
                    self.last_time = Instant::now();
                    let save = Save::new(
                        &self.jock,
                        &self.new_horse,
                        &self.curr_race
                    );
                    match save.save(){
                        Ok(_) => println!("Автосохранение прошло успешно"),
                        Err(_) => println!("Ошибка при автосохранении"),
                    }
                }

                // смена лошади в магазине и повышение уровня, если это требуется
                self.jock.level_up();
                match self.race_state{
                    RaceResult::Win | RaceResult::Lose => {
                        self.curr_race = Some(Race::new(cfg, self.jock.level).unwrap());
                        self.new_horse = Some(Horse::new(self.jock.level));
                        self.race_state = RaceResult::Wait;
                    },
                    RaceResult::Skip => {
                        self.curr_race = Some(Race::new(cfg, self.jock.level).unwrap());
                        self.race_state = RaceResult::Wait;
                    },
                    RaceResult::Wait => {
                        // при этом паттерне здесь ничего не нужно делать
                        // возможно, использование enum в данном случае - не лучшая идея
                    },
                }

                match self.jock.level{
                    30.. => print_game_menu_konstr(),
                    _ => print_game_menu(),
                }
                match getch() {
                    Ok(Key::Char('1')) => self.jock.about(),
                    Ok(Key::Char('2')) => interact_with_horses(&mut self.jock),
                    Ok(Key::Char('3')) => self.race_state = race(
                        self.curr_race.as_ref().unwrap(),
                        &mut self.jock,
                        cfg
                    ),
                    Ok(Key::Char('4')) => self.new_horse = buy_new_horse(
                        self.new_horse,
                        &mut self.jock
                    ),
                    Ok(Key::Char('5')) => {
                        let save = Save::new(
                            &self.jock,
                            &self.new_horse,
                            &self.curr_race
                        );
                        match save.save(){
                            Ok(_) => println!("Успешно сохранено"),
                            Err(msg) => println!("{}", msg),
                        }
                        thread::sleep(Duration::from_secs(3));
                    },
                    Ok(Key::Char('6')) => {
                        if self.jock.level < 30{ break; }
                        let custom_horse = Horse::custom_new();
                        if custom_horse.cost > self.jock.balance as u32{
                            println!("У вас недостаточно средств для покупки этой лошади!");
                        }
                        else{
                            println!("Вы хотите купить эту лошадь? 1 - да, иначе - нет.");
                            match getch(){
                                Ok(Key::Char('1')) => {
                                    self.jock.balance -= custom_horse.cost as i32;
                                    self.jock.add_horse(custom_horse);
                                },
                                _ => println!("Вы всегда можете изменить свой выбор."),
                            }
                        }
                    },
                    Ok(Key::Char('7')) => break,
                    _ => continue,
                }
            }
        }
    }

    // обертка для сохраняемых объектов
    #[derive(Serialize, Deserialize)]
    struct Save{
        jock: Jockey,
        horse: Option<Horse>,
        race: Option<Race>,
    }

    impl Save{
        fn new(jock: &Jockey, horse: &Option<Horse>, race: &Option<Race>) -> Self{
            Save{
                jock: jock.clone(),
                horse: horse.clone(),
                race: race.clone()
            }
        }

        fn save(self) -> Result<(), String>{
            let file: Result<File, Error> = File::create("save.json");
            if !file.is_ok() {
                return Err("Не удалось сохранить игру".into());
            }
            let mut file = file.unwrap();
            let str = serde_json::to_string(&self);
            match str {
                Ok(s) => match write!(file, "{}", s) {
                    Ok(_) => Ok(()),
                    Err(_) => Err("Не удалось сохранить игру".into()),
                }
                Err(_) => Err("Не удалось сохранить игру".into()),
            }
        }

        fn load() -> Result<Save, String>{
            let content = match read_to_string("save.json"){
                Ok(str) => str,
                Err(_) => return Err("Не удалось загрузить игру".into()),
            };
            let save: Result<Save, _> = serde_json::from_str(&content);
            match save{
                Ok(sv) => Ok(sv),
                Err(_) => Err("Не удалось загрузить игру".into()),
            }
        }
    }

    fn print_game_menu(){
        println!("1. Ваш жокей");
        println!("2. Лошади");
        println!("3. Гонка");
        println!("4. Новая лошадь");
        println!("5. Сохранить игру");
        println!("6. Выход");
    }

    fn print_game_menu_konstr(){
        println!("1. Ваш жокей");
        println!("2. Лошади");
        println!("3. Гонка");
        println!("4. Новая лошадь");
        println!("5. Сохранить игру");
        println!("6. Конструктор лошадей");
        println!("7. Выход");
    }

    pub fn start(cfg: &Config) {
        clear_cl();
        println!("Начало игры...");

        // ввод имени игрока
        println!("Введите имя персонажа");
        let mut name: String = "".to_string();
        loop {
            let input = input();
            if input.is_ok() {
                name = input.unwrap();
                break;
            }
            println!("Наверное, это не самое подходящее имя. Попробуйте другое.");
        }

        // переменные, хранящие информацию об игре
        let mut jock: Jockey = Jockey::new(name);
        jock.add_horse(Horse::new(jock.level));
        let last_time= Instant::now();
        let new_horse: Option<Horse> = None;
        let curr_race: Option<Race> = None;

        // действие с текущей гонкой(победили, проиграли, ожидание)
        let win_in_race = RaceResult::Win;

        let game = Game::new(
            jock,
            new_horse,
            curr_race,
            win_in_race,
            last_time
        );
        game.game(cfg);
    }

    pub fn loaded_game(cfg: &Config){
        let jock: Jockey;
        let new_horse: Option<Horse>;
        let curr_race: Option<Race>;
        let win_in_race = RaceResult::Wait;
        let last_time = Instant::now();

        // загрузка игры
        match Save::load(){
            Ok(save) => {
                let Save{ jock: jockey, horse, race } = save;
                jock = jockey;
                new_horse = horse;
                curr_race = race;
            }
            Err(msg) => {
                println!("{}", msg);
                thread::sleep(Duration::from_secs(3));
                return;
            }
        }

        let game = Game::new(
            jock,
            new_horse,
            curr_race,
            win_in_race,
            last_time
        );
        game.game(cfg);
    }

    fn look_horse(jock: &Jockey) -> (i32, usize, bool, Option<Horse>) {
        let mut cost: i32 = 0;
        let mut ind: usize = usize::MAX;
        let mut horse: Option<Horse> = None;
        let mut is_found: bool = false;
        let mut deleted: bool = false;
        println!("Введите имя лошади");
        let name = input().unwrap();
        for i in 0..jock.horses.len() {
            if jock.horses[i].name == name {
                // здесь создается копия
                // создание мутабельной ссылки будет нарушением правил заимствования
                horse = Some(jock.horses[i].clone());
                ind = i;
                is_found = true;
                break;
            }
        }
        if is_found {
            let profit: i32;
            loop {
                clear_cl();
                horse.as_ref().unwrap().print();
                println!("1. Тренировать");
                println!("2. Кормить");
                println!("3. Поить");
                println!("4. Почистить стойло");
                println!("5. Улучшить стойло");
                println!("6. Переименовать");
                println!("7. Продать");
                println!("8. Выход");
                match getch() {
                    Ok(Key::Char('1')) => horse.as_mut().unwrap().train(),
                    Ok(Key::Char('2')) => cost -= horse.as_mut().unwrap().feed(jock),
                    Ok(Key::Char('3')) => cost -= horse.as_mut().unwrap().drink(jock),
                    Ok(Key::Char('4')) => cost -= horse.as_mut().unwrap().clean_stall(jock),
                    Ok(Key::Char('5')) => cost -= horse.as_mut().unwrap().upgrade_stall(jock),
                    Ok(Key::Char('6')) => horse.as_mut().unwrap().rename(),
                    Ok(Key::Char('7')) => {
                        profit = horse.as_ref().unwrap().sell();
                        cost += profit;
                        deleted = true;
                        break;
                    },
                    Ok(Key::Char('8')) => break,
                    _ => continue,
                }
            }
        } else {
            println!("Лошади с таким именем нет.");
            thread::sleep(Duration::from_secs(3));
        }
        (cost, ind, deleted, horse)
    }

    fn interact_with_horses(jock: &mut Jockey) {
        loop {
            clear_cl();
            println!("1. Просмотреть лошадей");
            println!("2. Выбрать лошадь");
            println!("3. Выход");
            match getch() {
                Ok(Key::Char('1')) => jock.show_horses(),
                Ok(Key::Char('2')) => {
                    let (cost, ind, deleted, horse) = look_horse(jock);
                    if ind != usize::MAX {
                        jock.balance += cost;
                        if deleted {
                            jock.horses.remove(ind);
                        } else {
                            jock.horses[ind] = horse.unwrap();
                        }
                    }
                },
                Ok(Key::Char('3')) => break,
                _ => continue
            }
        }
    }

    fn race(race: &Race, jock: &mut Jockey, cfg: &Config) -> RaceResult {
        clear_cl();
        let mut res: RaceResult = RaceResult::Wait;
        let mut ind_of_horse: usize = 0;
        race.print();
        println!("Если хотите испытать свою лошадь, то введите ее имя");
        println!("Если хотите отказаться от этой гонки, то введите \"No\"(-500 деняк)");
        println!("Если хотите подготовиться к гонке, то введите что-нибудь иное");
        let choice = input().unwrap();
        match choice.as_str() {
            "No" => {
                if jock.balance >= 500 {
                    res = RaceResult::Skip;
                } else {
                    println!("У вас недостаточно денег");
                }
            }
            _ => {
                for i in 0..jock.horses.len() {
                    if jock.horses[i].name == choice {
                        if jock.horses[i].energy < 50 {
                            println!("Лошадь слишком устала, чтобы участвовать в гонках!");
                        } else {
                            jock.horses[i].energy -= 50;
                            if race.racing(&jock.horses[i], cfg){
                                res = RaceResult::Win;
                            }
                            else{
                                res = RaceResult::Lose;
                            }
                            ind_of_horse = i;
                        }
                        break;
                    }
                }
            }
        }
        match res {
            RaceResult::Win => {
                jock.horses[ind_of_horse].rest_energy();
                jock.balance += (jock.horses[ind_of_horse].gold_k() * race.prize as f32) as i32;
                jock.cnt_exp += (jock.horses[ind_of_horse].exp_k() * race.exp as f32) as u32;
                println!("Победа!");
            },
            RaceResult::Lose => {
                println!("Вот так неудача.");
            },
            RaceResult::Skip => {
                jock.balance -= 500;
                println!("Удачи в следующей гонке!");
            }
            RaceResult::Wait => println!("Ждем Вас!"),
        }
        thread::sleep(Duration::from_secs(3));
        res
    }

    fn buy_new_horse(mut horse: Option<Horse>, jock: &mut Jockey) -> Option<Horse> {
        clear_cl();
        let mut remain: Option<Horse> = None;
        if horse.is_none() {
            println!("Покупка лошади недоступна.");
            thread::sleep(Duration::from_secs(3));
        } else {
            horse.as_ref().unwrap().print();
            println!("Вы хотите купить эту лошадь?(Да - 1, нет - что-нибудь другое)");
            match getch() {
                Ok(Key::Char('1')) => {
                    if horse.as_ref().unwrap().cost as i32 > jock.balance {
                        println!("Недостаточно средств.");
                        thread::sleep(Duration::from_secs(3));
                        remain = horse;
                    } else {
                        horse
                            .as_mut()
                            .unwrap()
                            .name = format!("horse{}", jock.horses.len()+1);
                        jock.balance -= horse.as_ref().unwrap().cost as i32;
                        jock.add_horse(horse.unwrap());
                    }
                }
                _ => remain = horse,
            }
        }
        remain
    }
}