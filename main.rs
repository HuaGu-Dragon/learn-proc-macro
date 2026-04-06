// Write code here.
//
// To see what the code looks like after macro expansion:
//     $ cargo expand
//
// To run the code:
//     $ cargo run

fn main() {
    use derive_builder::Builder;

    #[allow(dead_code)]
    #[derive(Builder)]
    pub struct Command {
        executable: String,
        #[builder(each = "arg")]
        args: Option<Vec<String>>,
        #[builder(each = "env")]
        env: Vec<String>,
        current_dir: Option<String>,
    }
}
