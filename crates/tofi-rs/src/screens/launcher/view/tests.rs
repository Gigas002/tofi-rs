use super::*;
use crate::screens::launcher::tests::screen as launcher;
use crate::testing::FakePainter;

#[test]
fn drawing_remembers_how_many_results_fit() {
    let mut screen = launcher(&["a", "b", "c", "d"]);
    let mut painter = FakePainter::fitting(3);
    draw(&mut screen, &mut painter);
    assert_eq!(screen.entry.num_results_drawn, 3);
    assert_eq!(painter.frames.len(), 1);
    assert_eq!(painter.frames[0].results, ["a", "b", "c"]);
}
