// ============================================
// 🦀 Bootcamp Rust: Zero to Hero
// Week 01 - Project: Information System
// ============================================
//
// OBJECTIVE:
// Create a program that displays personal
// and bootcamp information in an organized way.
//
// RUN:
// $ cargo run
//
// ============================================

fn main() {
    show_banner();
    show_personal_info();
    show_bootcamp_info();
    show_statistics();
    show_footer();
}

/// Shows the welcome banner
fn show_banner() {
    println!("╔══════════════════════════════════════════╗");
    println!("║    🦀 BOOTCAMP RUST: ZERO TO HERO 🦀    ║");
    println!("╠══════════════════════════════════════════╣");
}

/// Shows student's personal information: name, role and location
fn show_personal_info() {
    // TODO: Declare the variables and print them inside the box
    // Hint: {:<30} pads the text with spaces up to 30 characters
    // let name = "Your Name";
    // println!("║  Student: {:<30} ║", name);
}

/// Shows bootcamp progress: week, topic and progress (1/25 weeks)
fn show_bootcamp_info() {
    // TODO: Calculate the percentage and draw it with create_progress_bar()
}

/// Shows daily statistics: energy and planned hours
fn show_statistics() {
    // TODO: Reuse create_progress_bar() for the energy
}

/// Shows the footer
fn show_footer() {
    // TODO: Close the box and add a farewell message
}

/// Creates a visual progress bar (already done: you will learn loops later)
/// Example: create_progress_bar(50, 10) returns "▓▓▓▓▓░░░░░"
#[allow(dead_code)] // remove this line when you use it
fn create_progress_bar(percentage: i32, length: i32) -> String {
    let filled = (percentage * length) / 100;
    let empty = length - filled;

    let mut bar = String::new();

    for _ in 0..filled {
        bar.push('▓');
    }

    for _ in 0..empty {
        bar.push('░');
    }

    bar
}
