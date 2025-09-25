use crossterm::{
    cursor, execute,
    terminal::{Clear, ClearType},
};
use notify_rust::Notification;
use serde::{Deserialize, Serialize};
use std::{fs, io::stdout, thread, time};

#[derive(Serialize, Deserialize, PartialEq)]
enum Phase {
    Focus,
    Break,
    LongBreak,
}

#[derive(Serialize, Deserialize)]
struct Pomodoro {
    focus_time: u32,
    break_time: u32,
    long_break_time: u32,
    time: u32,
    phase: Phase,
}

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    title: String,
    message: String,
}

impl Pomodoro {
    fn new() -> Self {
        Pomodoro {
            focus_time: 0,
            break_time: 0,
            long_break_time: 0,
            time: 0,
            phase: Phase::Focus,
        }
    }

    fn start(&mut self) {
        let phase = if self.focus_time == 0 {
            Phase::Focus
        } else if self.phase == Phase::Focus && self.focus_time % 4 != 0 {
            Phase::Break
        } else if self.focus_time % 4 == 0 && self.phase != Phase::LongBreak {
            Phase::LongBreak
        } else {
            Phase::Focus
        };

        let time = if self.time == 0 {
            match phase {
                Phase::Focus => 1500,
                Phase::Break => 300,
                Phase::LongBreak => 900,
                // TESTING PURPOSES
                // Phase::Focus => 3,
                // Phase::Break => 2,
                // Phase::LongBreak => 2,
            }
        } else {
            self.time
        };

        self.phase = phase;
        self.time = time;
    }

    fn tick(&mut self) {
        print_time(self);
        self.time -= 1;
    }
}

static mut TIME_PTR: *mut u32 = std::ptr::null_mut();

fn main() {
    let mut pomodoro = load_pomodoro();
    pomodoro.start();

    unsafe {
        TIME_PTR = &mut pomodoro.time;
    }

    ctrlc::set_handler(|| {
        unsafe {
            if !TIME_PTR.is_null() {
                let current_time = *TIME_PTR;
                let mut pomo = load_pomodoro();
                pomo.time = current_time;
                save_pomodoro(&pomo);
            }
        }
        std::process::exit(0);
    })
    .unwrap();

    loop {
        sleep(1);
        clear_terminal();

        match pomodoro.time {
            0 => {
                show_notification(&pomodoro.phase);
                match pomodoro.phase {
                    Phase::Focus => pomodoro.focus_time += 1,
                    Phase::Break => pomodoro.break_time += 1,
                    Phase::LongBreak => pomodoro.long_break_time += 1,
                }
                break;
            }
            _ => pomodoro.tick(),
        }
    }

    save_pomodoro(&pomodoro);
}

fn print_time(pomodoro: &Pomodoro) {
    let mins = pomodoro.time / 60;
    let secs = pomodoro.time % 60;

    let mins_format = match mins {
        n if n <= 9 => format!("0{mins}"),
        _ => format!("{mins}"),
    };

    let secs_format = match secs {
        n if n <= 9 => format!("0{secs}"),
        _ => format!("{secs}"),
    };

    let message = match pomodoro.phase {
        Phase::Focus => format!(
            "\n\tPush through, {}:{} remaining — you’ve got this 💪",
            mins_format, secs_format
        ),
        Phase::Break => format!(
            "\n\tRelax and recharge — {}:{} left of your break.",
            mins_format, secs_format
        ),
        Phase::LongBreak => format!(
            "\n\tEnjoy your long break — {}:{} left to recover.",
            mins_format, secs_format
        ),
    };

    println!("{message}");
}

fn clear_terminal() {
    let mut stdout = stdout();
    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0)).unwrap();
}

fn show_notification(phase: &Phase) {
    let message = match phase {
        Phase::Focus => get_message(phase),
        _ => get_message(phase),
    };

    Notification::new()
        .summary(&message.title)
        .body(&message.message)
        .show()
        .unwrap();

    match phase {
        Phase::Focus => println!("Next is break session"),
        _ => println!("Next is study session"),
    }
}

fn sleep(secs: u64) {
    thread::sleep(time::Duration::from_secs(secs));
}

static AFTER_FOCUS_JSON: &str = include_str!("./messages/focus_messages.json");
static AFTER_BREAK_JSON: &str = include_str!("./messages/break_messages.json");

fn get_message(phase: &Phase) -> Message {
    let messages: Vec<Message> = match phase {
        Phase::Focus => serde_json::from_str(AFTER_BREAK_JSON).unwrap(),
        _ => serde_json::from_str(AFTER_FOCUS_JSON).unwrap(),
    };
    let random_index = rand::random_range(0..messages.len());
    messages[random_index].clone()
}

fn save_pomodoro(pomodoro: &Pomodoro) {
    let string = serde_json::to_string(pomodoro).unwrap();
    fs::write("./pomodoro.json", string).unwrap();
}

fn load_pomodoro() -> Pomodoro {
    match fs::read_to_string("./pomodoro.json") {
        Ok(string) => serde_json::from_str(&string).unwrap(),
        Err(_) => Pomodoro::new(),
    }
}
