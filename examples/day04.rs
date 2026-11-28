#[derive(Debug)]
enum Attendance {
    Present,
    Excused,
}

#[derive(Debug)]
struct Student {
    name: String,
    score: u32,
    attendance: Attendance,
}

impl Student {
    fn passed(&self) -> bool {
        self.score >= 60
    }
}

fn attendance_label(attendance: &Attendance) -> &str {
    match attendance {
        Attendance::Present => "present",
        Attendance::Excused => "excused",
    }
}

fn main() {
    let roster = vec![
        Student {
            name: String::from("Ada"),
            score: 91,
            attendance: Attendance::Present,
        },
        Student {
            name: String::from("Bo"),
            score: 72,
            attendance: Attendance::Excused,
        },
        Student {
            name: String::from("Cy"),
            score: 48,
            attendance: Attendance::Present,
        },
    ];

    for student in &roster {
        let result = if student.passed() {
            "passed"
        } else {
            "needs review"
        };

        let attendance = attendance_label(&student.attendance);
        println!(
            "{}: {} ({attendance}, {result})",
            student.name, student.score
        );
    }

    println!("Class size: {}", roster.len());
}
