use min_infmachine_lltk::builder::*;
use min_infmachine_lltk::handler_builder::*;
use min_infmachine_lltk::*;

#[test]
fn test_handler_builder_1() {
    let mut builder = mi_simple_hbuilder_new_1(Some(1));
    {
        let (func1b, ret) = builder.add_routine("func1", false);
        let mut func1b = func1b.borrow_mut();
        func1b.i(MINF_MR);
        func1b.i(MINF_TBRF);
        func1b.i(MINF_TBB);
        func1b.i((MINF_TBRW1, MINF_TBRW0, ret));
    }
    {
        let (func2b, ret) = builder.add_routine("func2", true);
        let mut func2b = func2b.borrow_mut();
        func2b.i(MINF_MRW0);
        func2b.i(MINF_MAB);
        func2b.i((MINF_MARW0, MINF_MARW1));
        func2b.i((MINF_MR, ret));
    }
    builder.i(MINF_MRW0);
    builder.call_01("func1", MINF_MR);
    builder.i(MINF_TBR);
    builder.call_01("func1", MINF_MAR);
    builder.i(MINF_MRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_TBRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_STOP);
    assert_eq!(
        (
            vec![
                MinInfInstr::new(MINF_MRW0, MINF_MRW0, 1, 1),
                (MINF_MR, MINF_MR, 9, 9).into(),
                (MINF_TBR, MINF_TBR, 3, 3).into(),
                (MINF_MAR, MINF_MAR, 11, 11).into(),
                (MINF_MRW1, MINF_MRW1, 5, 5).into(),
                (MINF_TBR, MINF_TBR, 16, 16).into(),
                (MINF_TBRW1, MINF_TBRW1, 7, 7).into(),
                (MINF_TBR, MINF_TBR, 18, 18).into(),
                (MINF_STOP, MINF_STOP, 9, 9).into(),
                (MINF_MARW0, MINF_MARW0, 10, 10).into(),
                (MINF_MARF, MINF_MARF, 23, 23).into(),
                (MINF_MARW1, MINF_MARW1, 12, 12).into(),
                (MINF_MARF, MINF_MARF, 23, 23).into(),
                (MINF_MAB, MINF_MAB, 14, 14).into(),
                (MINF_MARW0, MINF_MARW0, 15, 15).into(),
                (MINF_MR, MINF_MR, 2, 4).into(),
                (MINF_TBRW0, MINF_TBRW0, 17, 17).into(),
                (MINF_TBRF, MINF_TBRF, 27, 27).into(),
                (MINF_TBRW1, MINF_TBRW1, 19, 19).into(),
                (MINF_TBRF, MINF_TBRF, 27, 27).into(),
                (MINF_TBB, MINF_TBB, 21, 21).into(),
                (MINF_TBRW0, MINF_TBRW0, 22, 22).into(),
                (MINF_MR, MINF_MR, 6, 8).into(),
                (MINF_MR, MINF_MR, 24, 24).into(),
                (MINF_TBRF, MINF_TBRF, 25, 25).into(),
                (MINF_TBB, MINF_TBB, 26, 26).into(),
                (MINF_TBRW1, MINF_TBRW0, 13, 13).into(),
                (MINF_MRW0, MINF_MRW0, 28, 28).into(),
                (MINF_MAB, MINF_MAB, 29, 29).into(),
                (MINF_MARW0, MINF_MARW1, 30, 30).into(),
                (MINF_MR, MINF_MR, 20, 20).into()
            ],
            vec![
                ("func1".to_string(), 23),
                ("func1_after_ret_0".to_string(), 2),
                ("func1_after_ret_1".to_string(), 4),
                ("func1_putret_x_0".to_string(), 9),
                ("func1_putret_x_1".to_string(), 11),
                ("func1_return".to_string(), 13),
                ("func1_return_id_0_0".to_string(), 14),
                ("func2".to_string(), 27),
                ("func2_after_ret_0".to_string(), 6),
                ("func2_after_ret_1".to_string(), 8),
                ("func2_putret_x_0".to_string(), 16),
                ("func2_putret_x_1".to_string(), 18),
                ("func2_return".to_string(), 20),
                ("func2_return_id_0_0".to_string(), 21)
            ]
        ),
        builder.to_code()
    );
}

#[test]
fn test_handler_builder_sv_1() {
    let mut builder = mi_std_sv_hbuilder_new_1(Some(1), 1);
    {
        let (func1b, ret) = builder.add_routine("func1", false);
        let mut func1b = func1b.borrow_mut();
        func1b.i(MINF_MR);
        func1b.i(MINF_TBRF);
        func1b.i(MINF_TBB);
        func1b.i((MINF_TBRW1, MINF_TBRW0, ret));
    }
    {
        let (func2b, ret) = builder.add_routine("func2", true);
        let mut func2b = func2b.borrow_mut();
        func2b.i(MINF_MRW0);
        func2b.i(MINF_MAB);
        func2b.i((MINF_MARW0, MINF_MARW1));
        func2b.i((MINF_MR, ret));
    }
    builder.i(MINF_MRW0);
    builder.call_01("func1", MINF_MR);
    builder.i(MINF_TBR);
    builder.call_01("func1", MINF_MAR);
    builder.i(MINF_MRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_TBRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_STOP);
    assert_eq!(
        (
            vec![
                MinInfInstr::new(MINF_MRW0, MINF_MRW0, 1, 1),
                (MINF_MR, MINF_MR, 9, 9).into(),
                (MINF_TBR, MINF_TBR, 3, 3).into(),
                (MINF_MAR, MINF_MAR, 11, 11).into(),
                (MINF_MRW1, MINF_MRW1, 5, 5).into(),
                (MINF_TBR, MINF_TBR, 16, 16).into(),
                (MINF_TBRW1, MINF_TBRW1, 7, 7).into(),
                (MINF_TBR, MINF_TBR, 18, 18).into(),
                (MINF_STOP, MINF_STOP, 9, 9).into(),
                (MINF_MARW0, MINF_MARW0, 10, 10).into(),
                (MINF_MARF, MINF_MARF, 23, 23).into(),
                (MINF_MARW1, MINF_MARW1, 12, 12).into(),
                (MINF_MARF, MINF_MARF, 23, 23).into(),
                (MINF_MAB, MINF_MAB, 14, 14).into(),
                (MINF_MARW0, MINF_MARW0, 15, 15).into(),
                (MINF_MR, MINF_MR, 2, 4).into(),
                (MINF_TBRW0, MINF_TBRW0, 17, 17).into(),
                (MINF_TBRF, MINF_TBRF, 27, 27).into(),
                (MINF_TBRW1, MINF_TBRW1, 19, 19).into(),
                (MINF_TBRF, MINF_TBRF, 27, 27).into(),
                (MINF_TBB, MINF_TBB, 21, 21).into(),
                (MINF_TBRW0, MINF_TBRW0, 22, 22).into(),
                (MINF_MR, MINF_MR, 6, 8).into(),
                (MINF_MR, MINF_MR, 24, 24).into(),
                (MINF_TBRF, MINF_TBRF, 25, 25).into(),
                (MINF_TBB, MINF_TBB, 26, 26).into(),
                (MINF_TBRW1, MINF_TBRW0, 13, 13).into(),
                (MINF_MRW0, MINF_MRW0, 28, 28).into(),
                (MINF_MAB, MINF_MAB, 29, 29).into(),
                (MINF_MARW0, MINF_MARW1, 30, 30).into(),
                (MINF_MR, MINF_MR, 20, 20).into()
            ],
            vec![
                ("func1".to_string(), 23),
                ("func1_after_ret_0".to_string(), 2),
                ("func1_after_ret_1".to_string(), 4),
                ("func1_putret_x_0".to_string(), 9),
                ("func1_putret_x_1".to_string(), 11),
                ("func1_return".to_string(), 13),
                ("func1_return_id_0_0".to_string(), 14),
                ("func2".to_string(), 27),
                ("func2_after_ret_0".to_string(), 6),
                ("func2_after_ret_1".to_string(), 8),
                ("func2_putret_x_0".to_string(), 16),
                ("func2_putret_x_1".to_string(), 18),
                ("func2_return".to_string(), 20),
                ("func2_return_id_0_0".to_string(), 21)
            ]
        ),
        builder.to_code()
    );
}

#[test]
fn test_handler_builder_sv_2() {
    let mut builder = mi_std_sv_hbuilder_new_1(Some(2), 1);
    {
        let (func1b, ret) = builder.add_routine("func1", false);
        let mut func1b = func1b.borrow_mut();
        func1b.i(MINF_MR);
        func1b.i(MINF_TBRF);
        func1b.call_01("func1", MINF_TBR);
        func1b.i(MINF_TBB);
        func1b.i((MINF_TBRW1, MINF_TBRW0, ret));
    }
    {
        let (func2b, ret) = builder.add_routine("func2", true);
        let mut func2b = func2b.borrow_mut();
        func2b.i(MINF_MRW0);
        func2b.i(MINF_MAB);
        func2b.i((MINF_MARW0, MINF_MARW1));
        func2b.call_01("func1", MINF_MAR);
        func2b.i((MINF_MR, ret));
    }
    builder.i(MINF_MRW0);
    builder.call_01("func1", MINF_MR);
    builder.i(MINF_TBR);
    builder.call_01("func1", MINF_MAR);
    builder.i(MINF_MRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_TBRW1);
    builder.call_01("func2", MINF_TBR);
    builder.i(MINF_STOP);
    // let (code, labels) = builder.to_code();
    // for c in code.into_iter() {
    //     println!("{}.into(),", c);
    // }
    // for (l, p) in labels {
    //     println!("({:?}.to_string(), {}),", l, p);
    // }
    assert_eq!(
        (
            vec![
                MinInfInstr::new(MINF_MRW0, MINF_MRW0, 1, 1),
                (MINF_MR, MINF_MR, 13, 13).into(),
                (MINF_TBR, MINF_TBR, 3, 3).into(),
                (MINF_MAR, MINF_MAR, 15, 15).into(),
                (MINF_MRW1, MINF_MRW1, 5, 5).into(),
                (MINF_TBR, MINF_TBR, 28, 28).into(),
                (MINF_TBRW1, MINF_TBRW1, 7, 7).into(),
                (MINF_TBR, MINF_TBR, 30, 30).into(),
                (MINF_STOP, MINF_STOP, 9, 9).into(),
                (MINF_MARW0, MINF_MARW0, 10, 10).into(),
                (MINF_MARF, MINF_MARF, 17, 17).into(),
                (MINF_MARW1, MINF_MARW1, 12, 12).into(),
                (MINF_MARF, MINF_MARF, 17, 17).into(),
                (MINF_MARW0, MINF_MARW0, 14, 14).into(),
                (MINF_MARF, MINF_MARF, 19, 19).into(),
                (MINF_MARW1, MINF_MARW1, 16, 16).into(),
                (MINF_MARF, MINF_MARF, 19, 19).into(),
                (MINF_MARW0, MINF_MARW0, 18, 18).into(),
                (MINF_MARF, MINF_MARF, 39, 39).into(),
                (MINF_MARW1, MINF_MARW1, 20, 20).into(),
                (MINF_MARF, MINF_MARF, 39, 39).into(),
                (MINF_MAB, MINF_MAB, 22, 22).into(),
                (MINF_MARW0, MINF_MARW0, 23, 23).into(),
                (MINF_MAB, MINF_MAB, 24, 26).into(),
                (MINF_MARW0, MINF_MARW0, 25, 25).into(),
                (MINF_MR, MINF_MR, 42, 48).into(),
                (MINF_MARW0, MINF_MARW0, 27, 27).into(),
                (MINF_MR, MINF_MR, 2, 4).into(),
                (MINF_TBRW0, MINF_TBRW0, 29, 29).into(),
                (MINF_TBRF, MINF_TBRF, 32, 32).into(),
                (MINF_TBRW1, MINF_TBRW1, 31, 31).into(),
                (MINF_TBRF, MINF_TBRF, 32, 32).into(),
                (MINF_TBRW0, MINF_TBRW0, 33, 33).into(),
                (MINF_TBRF, MINF_TBRF, 44, 44).into(),
                (MINF_TBB, MINF_TBB, 35, 35).into(),
                (MINF_TBRW0, MINF_TBRW0, 36, 36).into(),
                (MINF_TBB, MINF_TBB, 37, 37).into(),
                (MINF_TBRW0, MINF_TBRW0, 38, 38).into(),
                (MINF_MR, MINF_MR, 6, 8).into(),
                (MINF_MR, MINF_MR, 40, 40).into(),
                (MINF_TBRF, MINF_TBRF, 41, 41).into(),
                (MINF_TBR, MINF_TBR, 9, 9).into(),
                (MINF_TBB, MINF_TBB, 43, 43).into(),
                (MINF_TBRW1, MINF_TBRW0, 21, 21).into(),
                (MINF_MRW0, MINF_MRW0, 45, 45).into(),
                (MINF_MAB, MINF_MAB, 46, 46).into(),
                (MINF_MARW0, MINF_MARW1, 47, 47).into(),
                (MINF_MAR, MINF_MAR, 11, 11).into(),
                (MINF_MR, MINF_MR, 34, 34).into(),
            ],
            vec![
                ("func1".to_string(), 39),
                ("func1_after_ret_0".to_string(), 42),
                ("func1_after_ret_1".to_string(), 48),
                ("func1_after_ret_2".to_string(), 2),
                ("func1_after_ret_3".to_string(), 4),
                ("func1_putret_1_0".to_string(), 17),
                ("func1_putret_1_1".to_string(), 19),
                ("func1_putret_x_0".to_string(), 9),
                ("func1_putret_x_1".to_string(), 11),
                ("func1_putret_x_10".to_string(), 13),
                ("func1_putret_x_11".to_string(), 15),
                ("func1_return".to_string(), 21),
                ("func1_return_id_0_0".to_string(), 22),
                ("func1_return_id_1_0".to_string(), 24),
                ("func1_return_id_1_1".to_string(), 26),
                ("func2".to_string(), 44),
                ("func2_after_ret_0".to_string(), 6),
                ("func2_after_ret_1".to_string(), 8),
                ("func2_putret_1_0".to_string(), 32),
                ("func2_putret_x_0".to_string(), 28),
                ("func2_putret_x_1".to_string(), 30),
                ("func2_return".to_string(), 34),
                ("func2_return_id_0_0".to_string(), 35),
                ("func2_return_id_1_0".to_string(), 37),
            ]
        ),
        builder.to_code()
    );
}
