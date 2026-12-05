//! An embedder's application name replaces "GridCraft" in what a saved file says wrote it. Its own test binary:
//! the name is process-wide, and the in-crate tests expect the default.

use std::io::Read;

fn part(bytes: &[u8], name: &str) -> String {
    let mut out = String::new();
    zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap().by_name(name).unwrap().read_to_string(&mut out).unwrap();
    out
}

#[test]
fn a_set_app_name_is_what_saved_files_carry() {
    assert_eq!(gridcraft_core::app_name(), "GridCraft");
    assert!(!gridcraft_core::set_app_name("  "), "a blank name is refused");
    assert!(gridcraft_core::set_app_name("Acme <Sheets>"));
    assert!(!gridcraft_core::set_app_name("Other"), "only the first name counts");
    assert_eq!(gridcraft_core::app_name(), "Acme <Sheets>");

    let bytes = gridcraft_xlsx::write_xlsx(&gridcraft_model::Workbook::new()).unwrap();
    assert!(part(&bytes, "docProps/app.xml").contains("<Application>Acme &lt;Sheets&gt;</Application>"));
    let wb = part(&bytes, "xl/workbook.xml");
    assert!(wb.contains(r#"<fileVersion appName="acme &lt;sheets&gt;"/>"#), "{wb}");
}
