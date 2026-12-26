use unicode_segmentation::UnicodeSegmentation;

fn main() {
    let hello = String::from("नमस्ते");

    for e in hello.graphemes(true) {
        println!("{e}");
    }
}