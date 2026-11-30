// Throwaway (not committed): each container's translation for a 32-lane host, as `hash bytes digest`.
fn main() {
    victory_shader::emit::set_host_max_wave(32);
    for input in std::env::args().skip(1) {
        let bytes = std::fs::read(&input).expect("read");
        let name = std::path::Path::new(&input).file_name().unwrap().to_string_lossy().into_owned();
        let hash = name[..16].to_owned();
        match victory_shader::emit::with_shader(&hash, || victory_shader::emit::translate(&bytes)) {
            Ok(s) => {
                let mut h: u64 = 0xcbf29ce484222325;
                for &b in &s.dxil {
                    h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
                }
                println!("{hash} {} {h:016x}", s.dxil.len());
            }
            Err(e) => println!("{hash} FAIL {e}"),
        }
    }
}
