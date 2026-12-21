use super::style::*;
pub const JOBS: [(&str, &str, &str, usize, Tone); 4] = [
    ("Graphic Designer", "Bacolod City", "Hybrid", 16, PURPLE),
    ("Sales Associate", "Iloilo City", "On-site", 14, BLUE),
    ("Admin Assistant", "Bacolod City", "On-site", 11, TEAL),
    ("Content Writer", "Cebu City", "Remote", 7, GOLD),
];
pub const STAGES: [(&str, usize, Tone); 5] = [
    ("Applied", 22, BLUE),
    ("Screening", 13, PURPLE),
    ("Interview", 8, GOLD),
    ("Offer", 3, ROSE),
    ("Hired", 2, TEAL),
];

pub struct Person {
    pub initials: &'static str,
    pub name: &'static str,
    pub job: usize,
    pub stage: usize,
    pub source: &'static str,
    pub applied: &'static str,
    pub color: Tone,
}
const fn person(
    initials: &'static str,
    name: &'static str,
    job: usize,
    stage: usize,
    source: &'static str,
    applied: &'static str,
    color: Tone,
) -> Person {
    Person {
        initials,
        name,
        job,
        stage,
        source,
        applied,
        color,
    }
}
pub const PEOPLE: [Person; 10] = [
    person("MR", "Mika Reyes", 0, 0, "JobStreet", "21 Dec", TEAL),
    person("JS", "Joaquin Sy", 1, 1, "Referral", "21 Dec", BLUE),
    person("AT", "Andrea Tan", 2, 0, "Walk-in", "21 Dec", ROSE),
    person("CM", "Carlo Mendoza", 3, 1, "LinkedIn", "20 Dec", GOLD),
    person("LD", "Lara Dizon", 0, 2, "JobStreet", "19 Dec", PURPLE),
    person("GP", "Gio Perez", 1, 2, "Walk-in", "18 Dec", TEAL),
    person("NC", "Nina Cruz", 2, 2, "Referral", "17 Dec", BLUE),
    person("BM", "Bea Mercado", 3, 3, "LinkedIn", "16 Dec", GOLD),
    person("JL", "Jules Lopez", 1, 3, "JobStreet", "14 Dec", ROSE),
    person("RS", "Rina Santos", 2, 4, "Referral", "10 Dec", PURPLE),
];
pub const MEETINGS: [(&str, usize, &str); 3] = [
    ("9:30 AM", 4, "Video call"),
    ("1:00 PM", 5, "In person"),
    ("3:30 PM", 6, "Video call"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overview_counts_match() {
        assert_eq!(
            JOBS.iter().map(|j| j.3).sum::<usize>(),
            STAGES.iter().map(|s| s.1).sum::<usize>()
        );
        for (_, i, _) in MEETINGS {
            assert_eq!(PEOPLE[i].stage, 2);
        }
        for (i, (_, n, _)) in STAGES.iter().enumerate() {
            assert!(PEOPLE.iter().filter(|p| p.stage == i).count() <= *n);
        }
    }
}
