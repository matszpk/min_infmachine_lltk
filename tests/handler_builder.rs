use min_infmachine_lltk::builder::*;
use min_infmachine_lltk::handler::*;
use min_infmachine_lltk::handler_builder::*;
use min_infmachine_lltk::*;

#[test]
fn test_handler_builder_1() {
    let mut func1b = mi_simple_hbuilder_new_1(Some(4));
    func1b.i(MINF_MR);
    func1b.i(MINF_TBRF);
    func1b.i(MINF_TBB);
    func1b.i((MINF_TBRW1, MINF_TBRW0));
    let mut func2b = mi_simple_hbuilder_new_1(Some(4));
    func2b.i(MINF_MRW0);
    func2b.i(MINF_MAB);
    func2b.i((MINF_MARW0, MINF_MARW1));
    func2b.i(MINF_MR);
    let mut builder = mi_simple_hbuilder_new_1(Some(4));
    // builder.add_routine("func1", false, func1b);
    // builder.add_routine("func1", false, func1b);
}
