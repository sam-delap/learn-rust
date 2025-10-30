use std::io::{self, Write};

mod teams;
use teams::project_team;

const ALL_TEAMS: [&str; 32] = [
    "crd", "atl", "rav", "buf", "car", "chi", "cin", "cle", "dal", "den", "det", "gnb", "htx",
    "clt", "jax", "kan", "rai", "sdg", "ram", "mia", "min", "nwe", "nor", "nyg", "nyj", "phi",
    "pit", "sfo", "sea", "tam", "oti", "was",
];

const PASS_TD: i32 = 6;
const PASS_YD: f64 = 0.04;
const RUSH_REC_TD: i32 = 6;
const RUSH_REC_YD: f64 = 0.1;
const INTERCEPTION: i32 = -2;
const REC: i32 = 1;

fn main() {
    team_loop("blah.txt", ["all"].to_vec());
}

fn team_loop(filename: &str, mut teams: Vec<&str>) {
    if teams[0] == "all" {
        teams = ALL_TEAMS.to_vec();
    }
    for team_name in &teams {
        let mut response = String::new();
        print!("Would you like to project team {team_name}? ");
        io::stdout().flush().expect("Failed to flush output");
        io::stdin()
            .read_line(&mut response)
            .expect("Failed to get response");

        let trimmed_response = response.trim();
        println!("Gathered response {trimmed_response} from the user.");
        if trimmed_response != "y" {
            println!("The responses are not equal");
            continue;
        }

        print!("Do you need to do team-level projects for team {team_name}? ");
        io::stdout().flush().expect("Failed to flush output");
        response.clear();
        io::stdin()
            .read_line(&mut response)
            .expect("Failed to get response");
        let trimmed_response = response.trim();
        println!("Gathered response {trimmed_response} from the user.");
        if trimmed_response == "y" {
            println!("Doing team projections for team {team_name}");
            project_team(team_name);
        }
    }
}
