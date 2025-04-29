use min_infmachine_lltk::builder::*;
use min_infmachine_lltk::handler::*;
use min_infmachine_lltk::*;

fn create_table(f: impl Fn(MISimpleBuilder) -> MISimpleBuilder) -> Vec<usize> {
    let builder = MISimpleBuilder::new();
    let builder = f(builder);
    let code = builder.try_to_code().unwrap().0;
    to_table(code)
}

fn gen_return_handler_code(
    return_bits: usize,
    number: usize,
    temp_buffer: bool,
    forward: bool,
) -> Vec<usize> {
    create_table(|mut builder| {
        let mut ret_handler = RoutineHandler::<String>::new("routine0", temp_buffer, forward);
        builder.l("routine0");
        for i in 0..number {
            let cslabel = format!("code{}s", i);
            let cretlabel = format!("code{}_ret", i);
            ret_handler.add_label(&cslabel, cretlabel.into());
        }
        builder.i((MINF_MR, MinInfRel::from(ret_handler.jump_to_return())).into());
        for i in 0..number {
            let clabel = format!("code{}", i);
            let cslabel = format!("code{}s", i);
            let cretlabel = format!("code{}_ret", i);
            builder.l(clabel.clone());
            builder.i(MINF_MR.into());
            builder.i((MINF_MR, MinInfRel::from(ret_handler.jump_to_call(&cslabel))).into());
            builder.l(cretlabel.clone());
            builder.i(MINF_MR.into());
        }
        ret_handler.install_return(Some(return_bits), &mut builder);
        builder
    })
}

#[test]
fn test_routine_handler() {
    assert_eq!(
        gen_return_handler_code(3, 8, false, false),
        vec![
            117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95, 77, 78, 97, 80, 81, 99, 83, 84, 101,
            86, 87, 103, 89, 410, 297, 476, 297, 414, 299, 480, 299, 418, 301, 484, 301, 422, 303,
            488, 303, 426, 305, 492, 305, 430, 307, 496, 307, 434, 256, 500, 256, 54, 55, 56, 58,
            60, 259, 265, 271, 277, 0, 0, 117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95, 77, 78,
            97, 80, 81, 99, 83, 84, 101, 86, 87, 103, 89, 410, 297, 476, 297, 414, 299, 480, 299,
            418, 301, 484, 301, 422, 303, 488, 303, 426, 305, 492, 305, 430, 307, 496, 307, 434,
            256, 500, 256, 54, 55, 57, 59, 61, 262, 268, 274, 280, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 7, false, false),
        vec![
            112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94, 80, 81, 96, 83, 84, 98,
            86, 407, 292, 473, 292, 411, 294, 477, 294, 415, 296, 481, 296, 419, 298, 421, 300,
            487, 300, 425, 302, 491, 302, 429, 256, 495, 256, 49, 50, 51, 53, 55, 259, 265, 271,
            277, 0, 0, 0, 0, 0, 0, 0, 112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94,
            80, 81, 96, 83, 84, 98, 86, 407, 292, 473, 292, 411, 294, 477, 294, 415, 296, 481, 296,
            419, 298, 421, 300, 487, 300, 425, 302, 491, 302, 429, 256, 495, 256, 49, 50, 52, 54,
            56, 262, 268, 274, 277, 0, 0, 0, 0, 0, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 8, false, true),
        vec![
            181, 130, 153, 132, 133, 155, 135, 136, 157, 138, 139, 159, 141, 142, 161, 144, 145,
            163, 147, 148, 165, 150, 151, 167, 153, 794, 41, 924, 41, 798, 43, 928, 43, 802, 45,
            932, 45, 806, 47, 936, 47, 810, 49, 940, 49, 814, 51, 944, 51, 818, 0, 948, 0, 566,
            695, 568, 697, 572, 699, 576, 701, 131, 703, 137, 705, 143, 707, 149, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 181, 130,
            153, 132, 133, 155, 135, 136, 157, 138, 139, 159, 141, 142, 161, 144, 145, 163, 147,
            148, 165, 150, 151, 167, 153, 794, 41, 924, 41, 798, 43, 928, 43, 802, 45, 932, 45,
            806, 47, 936, 47, 810, 49, 940, 49, 814, 51, 944, 51, 818, 0, 948, 0, 566, 695, 570,
            697, 574, 699, 578, 701, 134, 703, 140, 705, 146, 707, 152, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 7, false, true),
        vec![
            112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94, 80, 81, 96, 83, 84, 98,
            86, 407, 36, 473, 36, 411, 38, 477, 38, 415, 40, 481, 40, 419, 42, 421, 44, 487, 44,
            425, 46, 491, 46, 429, 0, 495, 0, 305, 370, 307, 372, 311, 374, 315, 376, 67, 378, 73,
            380, 79, 382, 85, 0, 112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94, 80,
            81, 96, 83, 84, 98, 86, 407, 36, 473, 36, 411, 38, 477, 38, 415, 40, 481, 40, 419, 42,
            421, 44, 487, 44, 425, 46, 491, 46, 429, 0, 495, 0, 305, 370, 309, 372, 313, 374, 317,
            376, 70, 378, 76, 380, 82, 382, 85, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 8, true, false),
        vec![
            117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95, 77, 78, 97, 80, 81, 99, 83, 84, 101,
            86, 87, 103, 89, 666, 809, 732, 809, 670, 811, 736, 811, 674, 813, 740, 813, 678, 815,
            744, 815, 682, 817, 748, 817, 686, 819, 752, 819, 690, 768, 756, 768, 566, 567, 568,
            570, 572, 771, 777, 783, 789, 0, 0, 117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95,
            77, 78, 97, 80, 81, 99, 83, 84, 101, 86, 87, 103, 89, 666, 809, 732, 809, 670, 811,
            736, 811, 674, 813, 740, 813, 678, 815, 744, 815, 682, 817, 748, 817, 686, 819, 752,
            819, 690, 768, 756, 768, 566, 567, 569, 571, 573, 774, 780, 786, 792, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 7, true, false),
        vec![
            112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94, 80, 81, 96, 83, 84, 98,
            86, 663, 804, 729, 804, 667, 806, 733, 806, 671, 808, 737, 808, 675, 810, 677, 812,
            743, 812, 681, 814, 747, 814, 685, 768, 751, 768, 561, 562, 563, 565, 567, 771, 777,
            783, 789, 0, 0, 0, 0, 0, 0, 0, 112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78,
            94, 80, 81, 96, 83, 84, 98, 86, 663, 804, 729, 804, 667, 806, 733, 806, 671, 808, 737,
            808, 675, 810, 677, 812, 743, 812, 681, 814, 747, 814, 685, 768, 751, 768, 561, 562,
            564, 566, 568, 774, 780, 786, 789, 0, 0, 0, 0, 0, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 8, true, true),
        vec![
            181, 130, 153, 132, 133, 155, 135, 136, 157, 138, 139, 159, 141, 142, 161, 144, 145,
            163, 147, 148, 165, 150, 151, 167, 153, 1306, 1065, 1436, 1065, 1310, 1067, 1440, 1067,
            1314, 1069, 1444, 1069, 1318, 1071, 1448, 1071, 1322, 1073, 1452, 1073, 1326, 1075,
            1456, 1075, 1330, 1024, 1460, 1024, 1590, 1207, 1592, 1209, 1596, 1211, 1600, 1213,
            131, 1215, 137, 1217, 143, 1219, 149, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 181, 130, 153, 132, 133, 155, 135, 136,
            157, 138, 139, 159, 141, 142, 161, 144, 145, 163, 147, 148, 165, 150, 151, 167, 153,
            1306, 1065, 1436, 1065, 1310, 1067, 1440, 1067, 1314, 1069, 1444, 1069, 1318, 1071,
            1448, 1071, 1322, 1073, 1452, 1073, 1326, 1075, 1456, 1075, 1330, 1024, 1460, 1024,
            1590, 1207, 1594, 1209, 1598, 1211, 1602, 1213, 134, 1215, 140, 1217, 146, 1219, 152,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code(3, 7, true, true),
        vec![
            112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92, 77, 78, 94, 80, 81, 96, 83, 84, 98,
            86, 663, 548, 729, 548, 667, 550, 733, 550, 671, 552, 737, 552, 675, 554, 677, 556,
            743, 556, 681, 558, 747, 558, 685, 512, 751, 512, 817, 626, 819, 628, 823, 630, 827,
            632, 67, 634, 73, 636, 79, 638, 85, 0, 112, 66, 86, 68, 69, 88, 71, 72, 90, 74, 75, 92,
            77, 78, 94, 80, 81, 96, 83, 84, 98, 86, 663, 548, 729, 548, 667, 550, 733, 550, 671,
            552, 737, 552, 675, 554, 677, 556, 743, 556, 681, 558, 747, 558, 685, 512, 751, 512,
            817, 626, 821, 628, 825, 630, 829, 632, 70, 634, 76, 636, 82, 638, 85, 0
        ]
    );
}

fn gen_return_handler_code_rcall(
    return_bits: usize,
    number: usize,
    temp_buffer: bool,
    forward: bool,
) -> Vec<usize> {
    create_table(|mut builder| {
        let mut ret_handler = RoutineHandler::<String>::new("routine0", temp_buffer, forward);
        builder.l("routine0");
        builder.i((MINF_MR, MinInfRel::from(ret_handler.jump_to_return())).into());
        for i in 0..number {
            let clabel = format!("code{}", i);
            builder.l(clabel.clone());
            builder.i(MINF_MR.into());
            routine_call_01(&mut ret_handler, &mut builder, MINF_MR);
            builder.i(MINF_MR.into());
        }
        ret_handler.install_return(Some(return_bits), &mut builder);
        builder
    })
}

#[test]
fn test_routine_handler_rcall() {
    assert_eq!(
        gen_return_handler_code_rcall(3, 8, false, false),
        vec![
            117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95, 77, 78, 97, 80, 81, 99, 83, 84, 101,
            86, 87, 103, 89, 410, 297, 476, 297, 414, 299, 480, 299, 418, 301, 484, 301, 422, 303,
            488, 303, 426, 305, 492, 305, 430, 307, 496, 307, 434, 256, 500, 256, 54, 55, 56, 58,
            60, 259, 265, 271, 277, 0, 0, 117, 66, 89, 68, 69, 91, 71, 72, 93, 74, 75, 95, 77, 78,
            97, 80, 81, 99, 83, 84, 101, 86, 87, 103, 89, 410, 297, 476, 297, 414, 299, 480, 299,
            418, 301, 484, 301, 422, 303, 488, 303, 426, 305, 492, 305, 430, 307, 496, 307, 434,
            256, 500, 256, 54, 55, 57, 59, 61, 262, 268, 274, 280, 0, 0
        ]
    );
    assert_eq!(
        gen_return_handler_code_rcall(3, 8, false, true),
        vec![
            181, 130, 153, 132, 133, 155, 135, 136, 157, 138, 139, 159, 141, 142, 161, 144, 145,
            163, 147, 148, 165, 150, 151, 167, 153, 794, 41, 924, 41, 798, 43, 928, 43, 802, 45,
            932, 45, 806, 47, 936, 47, 810, 49, 940, 49, 814, 51, 944, 51, 818, 0, 948, 0, 566,
            695, 568, 697, 572, 699, 576, 701, 131, 703, 137, 705, 143, 707, 149, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 181, 130,
            153, 132, 133, 155, 135, 136, 157, 138, 139, 159, 141, 142, 161, 144, 145, 163, 147,
            148, 165, 150, 151, 167, 153, 794, 41, 924, 41, 798, 43, 928, 43, 802, 45, 932, 45,
            806, 47, 936, 47, 810, 49, 940, 49, 814, 51, 944, 51, 818, 0, 948, 0, 566, 695, 570,
            697, 574, 699, 578, 701, 134, 703, 140, 705, 146, 707, 152, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ]
    );
}

use min_infmachine::MinInfMachine;

// return table and stop step
fn gen_return_handler_run_test(
    return_bits: usize,
    number: usize,
    temp_buffer: bool,
    forward: bool,
    start: usize,
) -> (MinInfMachine<usize>, usize) {
    let mut builder = MISimpleBuilder::new();
    let start_label = format!("code{}", start);
    for _ in 0..10 {
        builder.i(MINF_TBRF.into());
        builder.i(MINF_MARF.into());
    }
    builder.i((MINF_MR, start_label).into());
    let mut ret_handler = RoutineHandler::<String>::new("routine0", temp_buffer, forward);
    builder.l("routine0");
    for i in 0..number {
        let cslabel = format!("code{}s", i);
        let cretlabel = format!("code{}_ret", i);
        ret_handler.add_label(&cslabel, cretlabel.into());
    }
    builder.i((MINF_MR, MinInfRel::from(ret_handler.jump_to_return())).into());

    for i in 0..number {
        let clabel = format!("code{}", i);
        let cslabel = format!("code{}s", i);
        let cretlabel = format!("code{}_ret", i);
        builder.l(&clabel);
        builder.i(MINF_MR.into());
        builder.i((MINF_MR, MinInfRel::from(ret_handler.jump_to_call(&cslabel))).into());
        builder.l(&cretlabel);
        builder.i(MINF_STOP.into());
        if i == start {
            builder.l("stop_step");
        }
    }
    ret_handler.install_return(Some(return_bits), &mut builder);
    builder.i(MINF_STOP.into());
    let (code, labels) = builder.try_to_code().unwrap();
    eprintln!("CodeLen: {:?}", code.len());
    let tbl = to_table(code);
    // eprintln!("Labels: {:?}", labels);
    // eprintln!("TBl: {:?}", tbl);
    let stop_step = labels[labels
        .binary_search_by_key(&"stop_step".to_string(), |(l, _)| l.clone())
        .unwrap()]
    .1;
    (MinInfMachine::new_with_table(tbl).unwrap(), stop_step)
}

#[test]
fn test_return_handler_run() {
    for temp_buffer in [false, true] {
        for forward in [false, true] {
            for return_bits in 0..5 {
                for number in 1..=1 << return_bits {
                    for start in 0..number {
                        eprintln!(
                            "SSX {} {} {} {} {}",
                            temp_buffer, forward, return_bits, number, start
                        );
                        let (mut machine, stop_step) = gen_return_handler_run_test(
                            return_bits,
                            number,
                            temp_buffer,
                            forward,
                            start,
                        );
                        machine.execute();
                        let state = machine
                            .state()
                            .into_iter()
                            .enumerate()
                            .fold(0, |a, (b, v)| a | (usize::from(*v) << b));
                        if temp_buffer {
                            assert_eq!(
                                10, machine.temp_buffer_pos,
                                "{} {} {} {} {}",
                                temp_buffer, forward, return_bits, number, start
                            );
                        } else {
                            assert_eq!(
                                10, machine.mem_address_pos,
                                "{} {} {} {} {}",
                                temp_buffer, forward, return_bits, number, start
                            );
                        }
                        eprintln!(
                            "SS {} {} {} {} {}: {} {}",
                            temp_buffer, forward, return_bits, number, start, state, stop_step
                        );
                        assert_eq!(
                            state, stop_step,
                            "{} {} {} {} {}",
                            temp_buffer, forward, return_bits, number, start
                        );
                    }
                }
            }
        }
    }
}

fn gen_data_handler_code(data_bits: usize, values: &[usize], temp_buffer: bool) -> Vec<usize> {
    create_table(|mut builder| {
        let mut dh = DataHandler::new("data0", data_bits, "end".into(), temp_buffer);
        for v in values {
            dh.put_data(*v);
        }
        dh.install_data(&mut builder);
        builder.l("end");
        builder.i(MINF_STOP.into());
        builder
    })
}

#[test]
fn test_data_handler() {
    assert_eq!(
        gen_data_handler_code(4, &[2, 5, 6, 7, 10, 13], false),
        vec![
            385, 12, 451, 14, 389, 16, 455, 16, 393, 18, 459, 20, 461, 22, 399, 24, 465, 24, 467,
            26, 405, 28, 407, 30, 473, 30, 411, 32, 477, 32, 415, 34, 481, 34, 960, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 385, 12, 451,
            14, 389, 16, 455, 16, 393, 18, 459, 20, 461, 22, 399, 24, 465, 24, 467, 26, 405, 28,
            407, 30, 473, 30, 411, 32, 477, 32, 415, 34, 481, 34, 960, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
        ]
    );
    assert_eq!(
        gen_data_handler_code(4, &[2, 5, 6, 7, 10, 13], true),
        vec![
            641, 524, 707, 526, 645, 528, 711, 528, 649, 530, 715, 532, 717, 534, 655, 536, 721,
            536, 723, 538, 661, 540, 663, 542, 729, 542, 667, 544, 733, 544, 671, 546, 737, 546,
            960, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 641, 524, 707, 526, 645, 528, 711, 528, 649, 530, 715, 532, 717, 534, 655, 536,
            721, 536, 723, 538, 661, 540, 663, 542, 729, 542, 667, 544, 733, 544, 671, 546, 737,
            546, 960, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0
        ]
    );
}
