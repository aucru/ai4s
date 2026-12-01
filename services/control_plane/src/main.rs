#![forbid(unsafe_code)]

fn main() {
    println!("AI4S Control Plane");
    println!("OS: {}", std::env::consts::OS);
    println!("ARCH: {}", std::env::consts::ARCH);
}

#[cfg(test)]
mod tests {
    #[test]
    fn initialization_test() {
        assert_eq!(env!("CARGO_PKG_NAME"), "ai4s_control_plane");
    }
}