use clap::{Command, Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(name = "gpa-calc")]
#[command(about="A simple Rust CLI gpa calculator", long_about=None)]

struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]

enum Commands {
    GradeEntry {
        class: String,
        percentage: f64,
        weight: u32,
    }, // cli command is grade-entry
    CurrentGrade {
        class: String,
    }, // cli command is current-grade
    ShowGrades {
        class: String,
    }, // cli command show-grades
}
#[derive(Serialize, Deserialize, Debug)]
struct Grade {
    class: String,
    percentage: f64,
    weight: u32,
}

impl std::fmt::Display for Grade {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:.1}% (weight: {})", self.percentage, self.weight)
    }
}

fn save_grade(class: String, percentage: f64, weight: u32) {
    let grade = Grade {
        class,
        percentage,
        weight,
    };
    let mut grades = load_grades();
    grades.push(grade);

    let file = std::fs::File::create("grades.json").unwrap();
    serde_json::to_writer_pretty(file, &grades);
}

fn load_grades() -> Vec<Grade> {
    match std::fs::read_to_string("grades.json") {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn calculate_gpa(class: &str, grades: &Vec<Grade>) -> f64 {
    let mut weighted_sum = 0.0;
    let mut total_weight = 0.0;
    for grade in grades {
        if grade.class == class {
            weighted_sum += grade.percentage * grade.weight as f64;
            total_weight += grade.weight as f64;
        }
    }

    if total_weight == 0.0 {
        0.0
    } else {
        weighted_sum / total_weight
    }
}

fn run_command(command: Commands) {
    match command {
        Commands::GradeEntry {
            class,
            percentage,
            weight,
        } => {
            save_grade(class.to_uppercase(), percentage, weight);
            println!("Grade {} weighted at {}% was added.", percentage, weight);
        }
        Commands::ShowGrades { class } => {
            let grades = load_grades();
            let class_entries: Vec<&Grade> = grades
                .iter()
                .filter(|val| val.class == class.to_uppercase())
                .collect();

            if class_entries.is_empty() {
                println!("No grades found for {}.", class)
            } else {
                println!("Grades for {}: ", class);
                for grade in class_entries {
                    println!(" {}", grade)
                }
            }
        }
        Commands::CurrentGrade { class } => {
            let grades = load_grades();
            println!(
                "Current grade for {} is {}",
                &class.to_uppercase(),
                calculate_gpa(&class.to_uppercase(), &grades)
            )
        }
        _ => println!("Not yet functionable"),
    }
}

fn main() {
    // let cli = Cli::parse();

    loop {
        print!("gpa-calc >> ");
        std::io::Write::flush(&mut std::io::stdout()).unwrap();

        let mut input = String::new();

        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "exit" || input == "quit" {
            break;
        }
        let words = std::iter::once("gpa-calc").chain(input.split_whitespace());

        match Cli::try_parse_from(words) {
            Ok(cli) => run_command(cli.command),
            Err(e) => println!("{e}"),
        }
    }
}
