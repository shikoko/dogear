// What Windows says when a folder goes to the Recycle Bin while a file in it is open for reading.
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

fn main() {
    for round in 0..3 {
        let folder = std::env::temp_dir().join(format!("bin-{round}-{}", std::process::id()));
        fs::create_dir_all(folder.join("note")).unwrap();
        let file = folder.join("note").join("note.json");
        fs::write(&file, "{}").unwrap();
        let open = fs::File::open(&file).unwrap();
        let closes = thread::spawn(move || {
            thread::sleep(Duration::from_millis(300));
            drop(open);
        });
        for at in 0..20 {
            let result = trash::delete(&folder);
            println!("round {round}, try {at}: {result:?}, folder there: {}, file there: {}", folder.exists(), Path::new(&file).exists());
            if result.is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        closes.join().unwrap();
    }
}
