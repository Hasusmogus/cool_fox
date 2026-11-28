// Throwaway (not committed): translate containers as for a 32-lane host; one line each.
fn main() {
    victory_shader::emit::set_host_max_wave(32);
    for input in std::env::args().skip(1) {
        let bytes = std::fs::read(&input).expect("read");
        let name = std::path::Path::new(&input).file_name().unwrap().to_string_lossy().into_owned();
        let hash = name[..16].to_owned();
        match victory_shader::emit::with_shader(&hash, || victory_shader::emit::translate(&bytes)) {
            Ok(_) => println!("{hash} ok"),
            Err(e) => println!("{hash} FAIL {e}"),
        }
    }
}
