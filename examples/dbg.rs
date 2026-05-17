use yoga::{Align, Direction, NodeRef, YG_UNDEFINED};
fn main() {
    let root = NodeRef::new();
    root.set_style_align_items(Align::FlexStart);
    root.set_style_width(100.0);
    root.set_style_height(100.0);
    let c = NodeRef::new();
    c.set_style_height(50.0);
    c.set_style_aspect_ratio(1.0);
    root.insert_child(&c, 0);
    root.calculate_layout(YG_UNDEFINED, YG_UNDEFINED, Direction::LTR);
    println!("c: w={} h={} l={} t={}", c.layout_width(), c.layout_height(), c.layout_left(), c.layout_top());
}
