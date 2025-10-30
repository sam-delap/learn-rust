use chrono::{DateTime, Local};

#[derive(Debug)]
struct Team<'a> {
    team_name: &'a str,
    current_year: DateTime<Local>,
}

pub fn project_team(team_name: &str) {
    let team = Team {
        team_name: team_name,
        current_year: Local::now(),
    };

    println!("{:?}", team);
}
