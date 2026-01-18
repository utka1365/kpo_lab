pub mod menu {
    use std::io::{Write, stdin, Error};
    use std::fs::{File, read_to_string};
    use std::collections::{HashSet};
    use std::{thread, time};
    use serde::{Serialize, Deserialize};
    use getch_rs::Key;
    use crate::logic::logic::{start, loaded_game};

    enum Menu {
        Start,
        Load,
        Settings,
        AboutProgramm,
        Exit
    }

    enum SettingsMenu {
        Difficulty,
        Duration,
        Reset,
        Exit
    }

    // обертка для параметров игры
    #[derive(Serialize, Deserialize)]
    pub struct Config {
        pub diff: String,
        pub dur: u8,
    }

    impl Config {
        // сброс настроек
        fn reset() -> Result<Config, String> {
            let str = read_to_string("basic_cfg.json");
            match str{
                Ok(s) => match serde_json::from_str::<Config>(&s) {
                    Ok(c) => Ok(c),
                    Err(_) => Err("Ошибка при загрузке базовых настроек".to_string()),
                }
                Err(_) => Err("Ошибка при загрузке базовых настроек".to_string()),
            }
        }
        // создание структуры, хранящей параметры игры
        fn new() -> Result<Config, String> {
            let str = read_to_string("cfg.json");
            let res: Result<Config, String>;
            match str{
                Ok(s) => {
                    match serde_json::from_str::<Config>(&s){
                        Ok(cfg) => res = Ok(cfg),
                        Err(_) => res = Self::reset(),
                    }
                }
                Err(_) => res = Self::reset(),
            }
            res
        }

        fn save_settings(&mut self) -> bool{
            let file = File::create("cfg.json");
            if !file.is_ok(){
                return false;
            }
            let mut file = file.unwrap();
            match write!(file, "{}", serde_json::to_string(self).unwrap()){
                Ok(_) => true,
                Err(_) => false,
            }
        }
    }

    // ввод с клавиатуры
    pub fn input() -> Result<String, String> {
        let reader = stdin();
        let mut str = String::new();
        let res: Result<String, String>;
        if !reader.read_line(&mut str).is_ok() {
            res = Err("Ошибка!".to_string());
        } else {
            res = Ok(str.trim().to_string());
        }
        res
    }

    pub fn getch() -> Result<Key, Error>{
        let g = getch_rs::Getch::new();
        let ch = g.getch();
        ch
    }

    // очистка терминала
    // стандартные средства не предоставляют такую возможность
    pub fn clear_cl(){
        print!("{}[2J", 27 as char);
    }

    fn print_menu() {
        println!("Лошади и гонки");
        println!("1.Начать игру");
        println!("2.Загрузить игру");
        println!("3.Настройки");
        println!("4.О программе");
        println!("5.Выход");
    }

    fn print_settings() {
        println!("1.Уровень сложности");
        println!("2.Продолжительность игры");
        println!("3.Сброс настроек");
        println!("4.Выход");
    }

    // загрузка уровней сложности в множество
    fn load_levels() -> Result<HashSet<String>, String> {
        let str = read_to_string("levels.json");
        match str{
            Ok(s) => match serde_json::from_str::<HashSet<String>>(&s) {
                Ok(set) => Ok(set),
                Err(_) => Err("Не удалось загрузить уровни сложности".to_string()),
            }
            Err(_) => Err("Не удалось загрузить уровни сложности".to_string()),
        }
    }

    fn settings(cfg: &mut Config) {
        clear_cl();
        let mut state: SettingsMenu;
        loop {
            print_settings();
            state = match getch(){
                Ok(Key::Char('1')) => SettingsMenu::Difficulty,
                Ok(Key::Char('2')) => SettingsMenu::Duration,
                Ok(Key::Char('3')) => SettingsMenu::Reset,
                Ok(Key::Char('4')) => SettingsMenu::Exit,
                _ => continue,
            };
            match state {
                SettingsMenu::Difficulty => {
                    clear_cl();
                    println!("текущий уровень сложности: {}", cfg.diff);
                    println!("Введите 1, если хотите изменить уровень сложности.
                    Иначе введите не 1.");
                    let local_choice: String = input().unwrap();
                    if local_choice == "1" {
                        let set: Result<HashSet<String>, String> = load_levels();
                        if !set.is_ok() {
                            panic!("{}", set.unwrap_err());
                        }
                        println!("Существующие уровни сложности:");
                        for level in set.as_ref().unwrap(){
                            println!("{level}");
                        }
                        let new_diff: String = input().unwrap();
                        for level in set.as_ref().unwrap() {
                            if *level == new_diff {
                                println!("Вы выбрали уровень сложности {}", level);
                                cfg.diff = level.clone();
                                break;
                            }
                        }
                    }
                },
                SettingsMenu::Duration => {
                    clear_cl();
                    println!("текущая продолжительность игры: {}", cfg.dur);
                    println!("Введите 1, если хотите изменить продолжительность игры.
                Иначе введите не 1.");
                    let choice: String = input().unwrap();
                    if choice == "1" {
                        println!("Введите продолжительность игры(от 1 до 5)");
                        let new_dur: String = input().unwrap();
                        match new_dur.as_str() {
                            "1" => cfg.dur = 1,
                            "2" => cfg.dur = 2,
                            "3"=> cfg.dur = 3,
                            "4"=> cfg.dur = 4,
                            "5"=> cfg.dur = 5,
                            _=> println!("Некорректный ввод")
                        }
                    }
                },
                SettingsMenu::Reset=> {
                    *cfg =  Config::reset().unwrap();
                },
                SettingsMenu::Exit=> {
                    if !cfg.save_settings(){
                        println!("Не удалось сохранить настройки.");
                        thread::sleep(time::Duration::from_secs(3));
                    }
                    break;
                },
            }
        }
    }

    pub fn about_programm(){
        println!("Версия программы: 0.5");
        println!("автор: Павел Вакулюк");
        let input: String = input().unwrap();
    }

    pub fn main_menu(){
        let mut state: Menu;
        let mut cfg: Config = Config::new().unwrap();
        loop{
            clear_cl();
            print_menu();
            state = match getch(){
                Ok(Key::Char('1')) => Menu::Start,
                Ok(Key::Char('2')) => Menu::Load,
                Ok(Key::Char('3')) => Menu::Settings,
                Ok(Key::Char('4')) => Menu::AboutProgramm,
                Ok(Key::Char('5')) => Menu::Exit,
                _ => continue,
            };
            match state{
                Menu::Start => start(&cfg),
                Menu::Load => loaded_game(&cfg),
                Menu::Settings => settings(&mut cfg),
                Menu::AboutProgramm => about_programm(),
                Menu::Exit => break
            }
        }
    }
}