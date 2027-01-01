//! Print issue/verify companions for every shipped fixture.

use megatheorem_receipt::{issue_named, verify};

fn main() {
    let names = [
        "clean",
        "union",
        "extra",
        "sorry",
        "real-2407.14091",
        "real-2610.39637-slice",
    ];
    let mut attempted = 0usize;
    let mut accepted = 0usize;
    for name in names {
        attempted += 1;
        match issue_named(name) {
            Ok(cert) => {
                let report = verify(&cert);
                if report.accepted() {
                    accepted += 1;
                }
                let c = report.companions();
                println!(
                    "{name}: verdict={} detail={} companions={:?}",
                    report.verdict().code(),
                    report.detail(),
                    c.map(|x| (
                        x.theorems_clean_extra,
                        x.theorems_named,
                        x.sorry_findings,
                        x.files_scanned,
                        x.yaml_unused_by_main,
                        x.yaml_megatheorems
                    ))
                );
            }
            Err(e) => println!("{name}: issue error {e}"),
        }
    }
    println!("accepted {accepted}/{attempted}");
}
