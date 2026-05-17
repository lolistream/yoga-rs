//! Empirical probe diagnostic for `text_fit_content_*` tests in
//! `tests/YGIntrinsicSizeTest.rs`.
//!
//! Reproduces the upstream `intrinsic_size_measure` helper verbatim and
//! drives every public-API probe sequence one could conceivably use to
//! recover `longest_word_width` (= 870 for the upstream test text). The
//! output table proves that no MeasureMode triple admits a signal that
//! distinguishes W = longest_word from neighbouring widths.
//!
//! Run with `cargo run --example probe_text_fit_content`.

use yoga::{FlexDirection, MeasureMode, NodeRef, Size};

const TEXT: &str = "Lorem ipsum sdafhasdfkjlasdhlkajsfhasldkfhasdlkahsdflkjasdhflaksdfasdlkjhasdlfjahsdfljkasdhalsdfhas dolor sit amet";

fn longest_word_width(text: &str, width_per_char: f32) -> f32 {
    let mut max_len: i32 = 0;
    let mut cur: i32 = 0;
    for c in text.chars() {
        if c == ' ' { if cur > max_len { max_len = cur; } cur = 0; }
        else { cur += 1; }
    }
    if cur > max_len { max_len = cur; }
    max_len as f32 * width_per_char
}

fn calculate_height(text: &str, measured_width: f32, width_per_char: f32, height_per_char: f32) -> f32 {
    if (text.len() as f32) * width_per_char <= measured_width {
        return height_per_char;
    }
    let words: Vec<&str> = text.split(' ').collect();
    let mut lines: f32 = 1.0;
    let mut current_line_length: f32 = 0.0;
    for word in &words {
        let word_width = (word.len() as f32) * width_per_char;
        if word_width > measured_width {
            if current_line_length > 0.0 { lines += 1.0; }
            lines += 1.0;
            current_line_length = 0.0;
        } else if current_line_length + word_width <= measured_width {
            current_line_length += word_width + width_per_char;
        } else {
            lines += 1.0;
            current_line_length = word_width + width_per_char;
        }
    }
    (if current_line_length == 0.0 { lines - 1.0 } else { lines }) * height_per_char
}

fn intrinsic(node: &NodeRef, text: &str, w: f32, wm: MeasureMode, h: f32, hm: MeasureMode) -> Size {
    let wpc = 10.0_f32;
    let hpc = 10.0_f32;
    let measured_width = match wm {
        MeasureMode::Exactly => w,
        MeasureMode::AtMost => (text.len() as f32 * wpc).min(w),
        MeasureMode::Undefined => text.len() as f32 * wpc,
    };
    let measured_height = match hm {
        MeasureMode::Exactly => h,
        MeasureMode::AtMost => {
            let ww = if node.style_flex_direction() == FlexDirection::Column {
                measured_width
            } else {
                longest_word_width(text, wpc).max(measured_width)
            };
            calculate_height(text, ww, wpc, hpc).min(h)
        }
        MeasureMode::Undefined => {
            let ww = if node.style_flex_direction() == FlexDirection::Column {
                measured_width
            } else {
                longest_word_width(text, wpc).max(measured_width)
            };
            calculate_height(text, ww, wpc, hpc)
        }
    };
    Size { width: measured_width, height: measured_height }
}

fn make_node(dir: FlexDirection) -> NodeRef {
    let n = NodeRef::new();
    n.set_style_flex_direction(dir);
    n
}

fn print_row(label: &str, n: &NodeRef, hm: MeasureMode, widths: &[f32]) {
    let probes: Vec<(f32, f32)> = widths
        .iter()
        .map(|&w| {
            let s = intrinsic(n, TEXT, w, MeasureMode::AtMost, f32::INFINITY, hm);
            (s.width, s.height)
        })
        .collect();
    print!("{:32}", label);
    for (w, (mw, mh)) in widths.iter().zip(probes.iter()) {
        print!(" W={:>5}=>(w={:>5.0},h={:>3.0})", w, mw, mh);
    }
    println!();
}

fn main() {
    let lww = longest_word_width(TEXT, 10.0);
    let text_len_10 = TEXT.len() as f32 * 10.0;
    println!("TEXT length = {} chars × 10 = {} px (max-content width)", TEXT.len(), text_len_10);
    println!("longest_word_width = {} px (target for fit-content)", lww);
    println!();

    let row = make_node(FlexDirection::Row);
    let col = make_node(FlexDirection::Column);

    println!("=== ROW direction probes (helper applies max(longest_word, W) to wrap-width) ===");
    let row_w = [0.0, 50.0, 200.0, 500.0, 800.0, 860.0, 869.0, 870.0, 871.0, 880.0, 950.0, 989.0, 990.0, 991.0, 1100.0, 1140.0];
    print_row("Row | AtMost width, AtMost ∞ height:", &row, MeasureMode::AtMost, &row_w);
    print_row("Row | AtMost width, Undefined h    :", &row, MeasureMode::Undefined, &row_w);
    // Exactly-width probes:
    let row_w_exact = [0.0, 100.0, 500.0, 869.0, 870.0, 871.0, 989.0, 990.0, 1140.0];
    print!("{:32}", "Row | Exactly width, AtMost ∞:");
    for w in row_w_exact.iter() {
        let s = intrinsic(&row, TEXT, *w, MeasureMode::Exactly, f32::INFINITY, MeasureMode::AtMost);
        print!(" W={:>5}=>(w={:>5.0},h={:>3.0})", w, s.width, s.height);
    }
    println!();
    println!();

    println!("=== COLUMN direction probes (helper uses measured_width directly, no longest_word bump) ===");
    let col_w = [0.0, 50.0, 80.0, 100.0, 110.0, 130.0, 140.0, 200.0, 500.0, 869.0, 870.0, 871.0, 990.0, 1140.0];
    print_row("Col | AtMost width, AtMost ∞:", &col, MeasureMode::AtMost, &col_w);
    println!();

    println!("=== Inferred longest_word from row-direction binary search ===");
    // Find largest W s.t. h(W, AtMost) == h(0, AtMost).
    let h0 = intrinsic(&row, TEXT, 0.0, MeasureMode::AtMost, f32::INFINITY, MeasureMode::AtMost).height;
    let mut lo = 0i32;
    let mut hi = TEXT.len() as i32 * 10 + 100;
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let h = intrinsic(&row, TEXT, mid as f32, MeasureMode::AtMost, f32::INFINITY, MeasureMode::AtMost).height;
        if (h - h0).abs() < 0.0001 { lo = mid; } else { hi = mid - 1; }
    }
    println!("h(0) = {}", h0);
    println!("Largest W where h_row(W) == h(0): {} px", lo);
    println!("Expected longest_word_width:       {} px", lww);
    println!("Inferred − expected:               {} px (off by this much)", lo as f32 - lww);
    println!();

    println!("=== Inferred longest_word from column-direction binary search ===");
    let h0c = intrinsic(&col, TEXT, 0.0, MeasureMode::AtMost, f32::INFINITY, MeasureMode::AtMost).height;
    let mut prev_h = h0c;
    let mut transitions = Vec::new();
    for w in 0..=(TEXT.len() as i32 * 10 + 10) {
        let h = intrinsic(&col, TEXT, w as f32, MeasureMode::AtMost, f32::INFINITY, MeasureMode::AtMost).height;
        if (h - prev_h).abs() > 0.0001 {
            transitions.push((w, prev_h, h));
            prev_h = h;
        }
    }
    println!("h_col(0) = {}", h0c);
    println!("All column transitions (W, h_before, h_after):");
    for (w, before, after) in &transitions {
        println!("  W = {}: {} → {}", w, before, after);
    }
    println!("None of these equals longest_word_width = {}", lww as i32);
    println!();

    println!("=== Conclusion ===");
    println!("Row probes: h transitions at W ∈ {{990, 1140}}; bisection converges to 989, not 870.");
    println!("Col probes: h transitions at W ∈ {{80, 110, 140, 990, 1140}}; none equal 870.");
    println!("No public-API probe sequence recovers longest_word_width (870) from intrinsic_size_measure.");
}
