use std::{
    fs,
    io::{Write, stderr, stdout},
    path::Path,
    process::Command,
};

use crate::io::print_items;

fn diff_type(
    folder: &str,
    from_version: &str,
    to_version: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let old_ini = format!("/etc/php/{}/{}/php.ini", from_version, folder);
    let old_exists = Path::new(&old_ini).exists();

    if !old_exists {
        return Ok(false);
    }

    println!("\nphp.ini diff for {}:", folder);

    let new_ini = format!("/etc/php/{}/{}/php.ini", to_version, folder);
    let new_exists = Path::new(&new_ini).exists();

    if !new_exists {
        println!("REMOVED");
        return Ok(true);
    }

    let output = Command::new("diff").arg(old_ini).arg(new_ini).output()?;

    stdout().write_all(&output.stdout)?;
    stderr().write_all(&output.stderr)?;

    Ok(true)
}

pub fn show_ini_diff(
    from_version: &str,
    to_version: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let paths = fs::read_dir(format!("/etc/php/{}", from_version)).unwrap();
    let mut shown = Vec::new();

    for path in paths {
        let file_name = path.unwrap().file_name();
        let folder = file_name.to_string_lossy().to_string();

        if diff_type(&folder, from_version, to_version)? {
            shown.push(folder);
        }
    }

    print!("\nShowed diff files for: ");
    print_items(shown);

    Ok(())
}
