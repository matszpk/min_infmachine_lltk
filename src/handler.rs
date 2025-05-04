use crate::builder::*;
use crate::*;

use std::collections::HashMap;

// IMPORTANT INFO: RoutineHandler and IndirectJumpHandler just zeroing data after reading.

#[derive(Clone, Debug)]
pub struct RoutineHandler<Label> {
    name: Label,
    label_map: HashMap<String, usize>,
    labels: Vec<Label>,
    // temp_buffer - if true then temp_buffer else mem_address.
    temp_buffer: bool,
    // forward - if true then forward moving else backward moving.
    forward: bool,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum RoutineHandlerSimpleError {
    #[error("RoutineHandler {0}: Label {1} already exists")]
    LabelAlreadyExists(String, String),
    #[error("RoutineHandler {0}: Label {1} not found")]
    LabelNotFound(String, String),
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum RoutineHandlerError<LAE, BAE> {
    #[error("RoutineHandler {0}: ReturnBits over usize length")]
    ReturnBitsOverLength(String),
    #[error("RoutineHandler {0}: ReturnBits too small to hold {1} returns")]
    ReturnBitsTooSmall(String, usize),
    #[error("RoutineHandler {0}: LabelError {1}")]
    LabelError(String, LAE),
    #[error("RoutineHandler {0}: BuilderError {1}")]
    BuilderError(String, BAE),
}

impl<Label> RoutineHandler<Label>
where
    Label: Clone + std::fmt::Display + From<String>,
    MinInfRel<Label>: From<Label>,
{
    pub fn new(name: &str, temp_buffer: bool, forward: bool) -> Self {
        Self {
            name: name.to_string().into(),
            label_map: HashMap::new(),
            labels: vec![],
            temp_buffer,
            forward,
        }
    }
    pub fn new_mem_address_backward(name: &str) -> Self {
        Self::new(name, false, false)
    }
    pub fn new_mem_address_forward(name: &str) -> Self {
        Self::new(name, false, true)
    }
    pub fn new_temp_buffer_backward(name: &str) -> Self {
        Self::new(name, true, false)
    }
    pub fn new_temp_buffer_forward(name: &str) -> Self {
        Self::new(name, true, true)
    }

    pub fn new_l<L>(name: L, temp_buffer: bool, forward: bool) -> Self
    where
        Label: From<L>,
    {
        Self {
            name: name.into(),
            label_map: HashMap::new(),
            labels: vec![],
            temp_buffer,
            forward,
        }
    }
    pub fn new_mem_address_backward_l<L>(name: L) -> Self
    where
        Label: From<L>,
    {
        Self::new_l(name, false, false)
    }
    pub fn new_mem_address_forward_l<L>(name: L) -> Self
    where
        Label: From<L>,
    {
        Self::new_l(name, false, true)
    }
    pub fn new_temp_buffer_backward_l<L>(name: L) -> Self
    where
        Label: From<L>,
    {
        Self::new_l(name, true, false)
    }
    pub fn new_temp_buffer_forward_l<L>(name: L) -> Self
    where
        Label: From<L>,
    {
        Self::new_l(name, true, true)
    }

    pub fn name(&self) -> &Label {
        &self.name
    }

    pub fn temp_buffer(&self) -> bool {
        self.temp_buffer
    }

    pub fn forward(&self) -> bool {
        self.forward
    }

    pub fn try_add_label(
        &mut self,
        label_name: &str,
        label: Label,
    ) -> Result<(), RoutineHandlerSimpleError> {
        let count = self.label_map.len();
        if self
            .label_map
            .insert(label_name.to_string(), count)
            .is_some()
        {
            return Err(RoutineHandlerSimpleError::LabelAlreadyExists(
                self.name.to_string(),
                label_name.to_string(),
            ));
        }
        self.labels.push(label);
        Ok(())
    }

    pub fn add_label(&mut self, label_name: &str, label: Label) {
        self.try_add_label(label_name, label).unwrap();
    }

    pub fn try_jump_to_call(&self, label_name: &str) -> Result<Label, RoutineHandlerSimpleError> {
        if let Some(id) = self.label_map.get(label_name) {
            Ok(format!("{}_putret_x_{:b}", self.name, id).into())
        } else {
            return Err(RoutineHandlerSimpleError::LabelAlreadyExists(
                self.name.to_string(),
                label_name.to_string(),
            ));
        }
    }

    pub fn jump_to_call(&self, label_name: &str) -> Label {
        self.try_jump_to_call(label_name).unwrap()
    }

    pub fn jump_to_next_call(&self) -> Label {
        format!("{}_putret_x_{:b}", self.name, self.label_map.len()).into()
    }

    pub fn jump_to_return(&self) -> Label {
        format!("{}_return", self.name).into()
    }

    // Install routines to process return mem_address or temp_buffer in backward/forward.
    // Return id used to determine return state will be stored before
    // current positon of MA/TB. Return id will be read in forward/backward direction.
    // After reading return id MA/TB will be after return_address.
    pub fn try_install_return<Builder, Instr>(
        self,
        return_bits: Option<usize>,
        builder: &mut Builder,
    ) -> Result<
        (),
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    {
        let return_bits = return_bits.unwrap_or(calc_log_bits(self.label_map.len()));
        if !(return_bits <= (usize::BITS as usize)) {
            return Err(RoutineHandlerError::ReturnBitsOverLength(
                self.name.to_string(),
            ));
        }
        if !((1usize << return_bits) >= self.label_map.len()) {
            return Err(RoutineHandlerError::ReturnBitsTooSmall(
                self.name.to_string(),
                self.label_map.len(),
            ));
        }
        self.try_install_put_return(return_bits, builder)?;
        self.try_install_return_return(return_bits, builder)
    }

    pub fn install_return<Builder, Instr>(self, return_bits: Option<usize>, builder: &mut Builder)
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
        <Builder as MinInfLabelTrait<Label>>::Error: Debug,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
    {
        self.try_install_return(return_bits, builder).unwrap();
    }

    #[inline]
    fn b_label<Builder, Instr, L>(
        &self,
        builder: &mut Builder,
        label: L,
    ) -> Result<
        (),
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        L: Clone + Debug,
        Label: From<L>,
    {
        builder
            .try_add_label(label)
            .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))
    }

    #[inline]
    fn b_instr<Builder, Instr>(
        &self,
        builder: &mut Builder,
        instr: Instr,
    ) -> Result<
        (),
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    {
        builder
            .try_add_instr(instr)
            .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))
    }

    fn try_install_put_return<Builder, Instr>(
        &self,
        return_bits: usize,
        builder: &mut Builder,
    ) -> Result<
        (),
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    {
        if self.label_map.is_empty() {
            return Ok(());
        }
        let (xxb, xxrw0, xxrw1) = if self.temp_buffer {
            (
                if self.forward { MINF_TBRF } else { MINF_TBB },
                MINF_TBRW0,
                MINF_TBRW1,
            )
        } else {
            (
                if self.forward { MINF_MARF } else { MINF_MAB },
                MINF_MARW0,
                MINF_MARW1,
            )
        };
        if return_bits == 0 {
            let label = if return_bits != 0 {
                format!("{}_putret_{1}_{2:01$b}", self.name, 0, 0)
            } else {
                format!("{}_putret_x_{:b}", self.name, 0)
            }
            .into();
            self.b_label(builder, label)?;
            self.b_instr(
                builder,
                (
                    MINF_MR,
                    MINF_MR,
                    self.name.clone().into(),
                    self.name.clone().into(),
                )
                    .into(),
            )?;
            return Ok(());
        }
        let label_num = self.label_map.len();
        for b in 0..return_bits {
            let level = return_bits - b - 1;
            // id_shifted - shifted id by (b + 1) bits right.
            for id_shifted in 0..((label_num + ((1 << b) - 1)) >> b) {
                let label = if level + 1 != return_bits {
                    format!("{}_putret_{1}_{2:01$b}", self.name, level + 1, id_shifted)
                } else {
                    format!("{}_putret_x_{:b}", self.name, id_shifted)
                }
                .into();
                self.b_label(builder, label)?;
                let bit = (id_shifted & 1) != 0;
                let rw = if bit { xxrw1 } else { xxrw0 };
                if b + 1 == return_bits {
                    // if last stage then jump to routine.
                    self.b_instr(builder, (rw, rw, 1isize.into(), 1isize.into()).into())?;
                    self.b_instr(
                        builder,
                        (xxb, xxb, self.name.clone().into(), self.name.clone().into()).into(),
                    )?;
                } else {
                    // if not last bit then jump to state in next stage.
                    let label: Label = if level != return_bits {
                        format!("{}_putret_{1}_{2:01$b}", self.name, level, id_shifted >> 1)
                    } else {
                        format!("{}_putret_x_{:b}", self.name, id_shifted)
                    }
                    .into();
                    self.b_instr(builder, (rw, rw, 1isize.into(), 1isize.into()).into())?;
                    self.b_instr(
                        builder,
                        (xxb, xxb, label.clone().into(), label.into()).into(),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn try_install_return_return<Builder, Instr>(
        &self,
        return_bits: usize,
        builder: &mut Builder,
    ) -> Result<
        (),
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    {
        self.b_label(builder, format!("{}_return", self.name))?;
        if self.label_map.is_empty() {
            return Ok(());
        }
        if return_bits == 0 {
            self.b_instr(
                builder,
                (
                    MINF_MR,
                    MINF_MR,
                    self.labels[0].clone().into(),
                    self.labels[0].clone().into(),
                )
                    .into(),
            )?;
            return Ok(());
        }
        let (xxrw0, xxb) = if self.temp_buffer {
            (MINF_TBRW0, if self.forward { MINF_TBB } else { MINF_TBRF })
        } else {
            (MINF_MARW0, if self.forward { MINF_MAB } else { MINF_MARF })
        };
        let label_num = self.label_map.len();
        self.b_instr(builder, (xxb, xxb, 1isize.into(), 1isize.into()).into())?;
        for b in (0..return_bits).rev() {
            for id_shifted in 0..((label_num + ((1 << (b + 1)) - 1)) >> (b + 1)) {
                let id = id_shifted << (b + 1);
                let level = return_bits - b - 1;
                let root_name =
                    format!("{}_return_id_{1}_{2:01$b}", self.name, level, id_shifted).into();
                self.b_label(builder, root_name)?;
                self.b_instr(builder, (xxrw0, xxrw0, 1isize.into(), 1isize.into()).into())?;
                let label_num_shifted_2 = (label_num + ((1 << b) - 1)) >> b;
                if b != 0 {
                    let child0_name: Label = format!(
                        "{}_return_id_{1}_{2:01$b}",
                        self.name,
                        level + 1,
                        (id_shifted << 1)
                    )
                    .into();
                    let child1_name = if (id_shifted << 1) + 1 < label_num_shifted_2 {
                        format!(
                            "{}_return_id_{1}_{2:01$b}",
                            self.name,
                            level + 1,
                            (id_shifted << 1) + 1
                        )
                        .into()
                    } else {
                        child0_name.clone()
                    };
                    self.b_instr(
                        builder,
                        (xxb, xxb, child0_name.into(), child1_name.into()).into(),
                    )?;
                } else {
                    let next_label = if id + 1 < label_num {
                        self.labels[id + 1].clone()
                    } else {
                        self.labels[id].clone()
                    };
                    self.b_instr(
                        builder,
                        (
                            MINF_MR,
                            MINF_MR,
                            self.labels[id].clone().into(),
                            next_label.into(),
                        )
                            .into(),
                    )?;
                }
            }
        }
        Ok(())
    }
}

pub fn try_routine_call_01<Builder, Label, Instr>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
{
    try_routine_call(rh, builder, func, func)
}

pub fn try_routine_call<Builder, Label, Instr>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
{
    let ret_label = format!("{}_after_ret_{}", rh.name, rh.label_map.len());
    rh.add_label(&ret_label, ret_label.clone().into());
    rh.b_instr(
        builder,
        (
            func_fr0,
            func_fr1,
            rh.jump_to_call(&ret_label).into(),
            rh.jump_to_call(&ret_label).into(),
        )
            .into(),
    )?;
    rh.b_label(builder, ret_label.clone())?;
    Ok(())
}

pub fn try_routine_call_fr0_01<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
    rel: IntoRel,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
{
    try_routine_call_fr0(rh, builder, func, func, rel)
}

pub fn try_routine_call_fr0<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
    rel: IntoRel,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
{
    let ret_label = format!("{}_after_ret_{}", rh.name, rh.label_map.len());
    rh.add_label(&ret_label, ret_label.clone().into());
    rh.b_instr(
        builder,
        (func_fr0, func_fr1, rh.jump_to_call(&ret_label), rel).into(),
    )?;
    rh.b_label(builder, ret_label.clone())?;
    Ok(())
}

pub fn try_routine_call_fr1_01<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
    rel: IntoRel,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
{
    try_routine_call_fr1(rh, builder, func, func, rel)
}

pub fn try_routine_call_fr1<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
    rel: IntoRel,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
{
    let ret_label = format!("{}_after_ret_{}", rh.name, rh.label_map.len());
    rh.add_label(&ret_label, ret_label.clone().into());
    rh.b_instr(
        builder,
        (func_fr0, func_fr1, rel, rh.jump_to_call(&ret_label)).into(),
    )?;
    rh.b_label(builder, ret_label.clone())?;
    Ok(())
}

pub fn try_routine_call_2_01<Builder, Label, Instr>(
    rh_fr0: &mut RoutineHandler<Label>,
    rh_fr1: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
{
    try_routine_call_2(rh_fr0, rh_fr1, builder, func, func)
}

pub fn try_routine_call_2<Builder, Label, Instr>(
    rh_fr0: &mut RoutineHandler<Label>,
    rh_fr1: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
) -> Result<
    (),
    RoutineHandlerError<
        <Builder as MinInfLabelTrait<Label>>::Error,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
    >,
>
where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
{
    let ret_label_fr0 = format!("{}_after_ret_{}", rh_fr0.name, rh_fr0.label_map.len());
    let ret_label_fr1 = format!("{}_after_ret_{}", rh_fr1.name, rh_fr1.label_map.len());
    rh_fr0.add_label(&ret_label_fr0, ret_label_fr1.clone().into());
    rh_fr1.add_label(&ret_label_fr1, ret_label_fr1.clone().into());
    rh_fr0.b_instr(
        builder,
        (
            func_fr0,
            func_fr1,
            rh_fr0.jump_to_call(&ret_label_fr0).into(),
            rh_fr1.jump_to_call(&ret_label_fr1).into(),
        )
            .into(),
    )?;
    rh_fr0.b_label(builder, ret_label_fr0.clone())?;
    rh_fr1.b_label(builder, ret_label_fr1.clone())?;
    Ok(())
}

//

pub fn routine_call_01<Builder, Label, Instr>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_01(rh, builder, func).unwrap();
}

pub fn routine_call<Builder, Label, Instr>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call(rh, builder, func_fr0, func_fr1).unwrap();
}

pub fn routine_call_fr0_01<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
    rel: IntoRel,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_fr0_01(rh, builder, func, rel).unwrap();
}

pub fn routine_call_fr0<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
    rel: IntoRel,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_fr0(rh, builder, func_fr0, func_fr1, rel).unwrap();
}

pub fn routine_call_fr1_01<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
    rel: IntoRel,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_fr1_01(rh, builder, func, rel).unwrap();
}

pub fn routine_call_fr1<Builder, Label, Instr, IntoRel>(
    rh: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
    rel: IntoRel,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
    MinInfRel<Label>: From<Label> + From<IntoRel>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_fr1(rh, builder, func_fr0, func_fr1, rel).unwrap();
}

pub fn routine_call_2_01<Builder, Label, Instr>(
    rh_fr0: &mut RoutineHandler<Label>,
    rh_fr1: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func: MinInfFunc,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_2_01(rh_fr0, rh_fr1, builder, func).unwrap();
}

pub fn routine_call_2<Builder, Label, Instr>(
    rh_fr0: &mut RoutineHandler<Label>,
    rh_fr1: &mut RoutineHandler<Label>,
    builder: &mut Builder,
    func_fr0: MinInfFunc,
    func_fr1: MinInfFunc,
) where
    Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
{
    try_routine_call_2(rh_fr0, rh_fr1, builder, func_fr0, func_fr1).unwrap();
}

// DataHandler

#[derive(Clone, Debug, thiserror::Error)]
pub enum DataHandlerError<LAE, BAE> {
    #[error("DataHandler {0}: LabelError {1}")]
    LabelError(String, LAE),
    #[error("DataHandler {0}: BuilderError {1}")]
    BuilderError(String, BAE),
}

#[derive(Clone, Debug)]
pub struct DataHandler<Label> {
    name: Label,
    // number of bits used to store return id
    data_bits: usize,
    jump: Label,
    values: Vec<bool>,
    // temp_buffer - if true then temp_buffer else mem_address.
    temp_buffer: bool,
}

impl<Label> DataHandler<Label>
where
    Label: Clone + std::fmt::Display + From<String>,
{
    pub fn new(name: &str, data_bits: usize, jump: Label, temp_buffer: bool) -> Self {
        assert!(data_bits < usize::BITS as usize);
        Self {
            name: name.to_string().into(),
            jump,
            data_bits,
            values: vec![false; 1 << data_bits],
            temp_buffer,
        }
    }
    pub fn new_l<L>(name: L, data_bits: usize, jump: Label, temp_buffer: bool) -> Self
    where
        Label: From<L>,
    {
        assert!(data_bits < usize::BITS as usize);
        Self {
            name: name.into(),
            jump,
            data_bits,
            values: vec![false; 1 << data_bits],
            temp_buffer,
        }
    }

    pub fn name(&self) -> &Label {
        &self.name
    }

    pub fn data_bits(&self) -> usize {
        self.data_bits
    }

    pub fn jump(&self) -> Label {
        self.jump.clone()
    }

    pub fn temp_buffer(&self) -> bool {
        self.temp_buffer
    }

    // returns OutState that put given data
    pub fn data_jump(&mut self, data: usize) -> Label {
        format!("{}_putdata_{1}_{2:01$b}", self.name, self.data_bits, data).into()
    }

    // returns OutState that put given data
    pub fn put_data(&mut self, data: usize) -> Label {
        self.values[data] = true;
        self.data_jump(data)
    }

    #[inline]
    fn b_label<Builder, Instr, L>(
        &self,
        builder: &mut Builder,
        label: L,
    ) -> Result<
        (),
        DataHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        L: Clone + Debug,
        Label: From<L>,
    {
        builder
            .try_add_label(label)
            .map_err(|e| DataHandlerError::LabelError(self.name.to_string(), e))
    }

    #[inline]
    fn b_instr<Builder, Instr>(
        &self,
        builder: &mut Builder,
        instr: Instr,
    ) -> Result<
        (),
        DataHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    {
        builder
            .try_add_instr(instr)
            .map_err(|e| DataHandlerError::BuilderError(self.name.to_string(), e))
    }

    pub fn try_install_data<Builder, Instr>(
        self,
        builder: &mut Builder,
    ) -> Result<
        (),
        DataHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
        MinInfRel<Label>: From<Label>,
    {
        if self.data_bits == 0 {
            self.b_instr(
                builder,
                (
                    MINF_MR,
                    MINF_MR,
                    self.name.clone().into(),
                    self.name.clone().into(),
                )
                    .into(),
            )?;
            return Ok(());
        }
        let (xxrw0, xxrw1, xxmv) = if self.temp_buffer {
            (MINF_TBRW0, MINF_TBRW1, MINF_TBRF)
        } else {
            (MINF_MARW0, MINF_MARW1, MINF_MARF)
        };
        let mut values = self.values.clone();
        for level in (0..self.data_bits).rev() {
            for (id_shifted, used) in values.iter().enumerate() {
                if *used {
                    let label =
                        format!("{}_putdata_{1}_{2:01$b}", self.name, level + 1, id_shifted);
                    self.b_label(builder, label.into())?;
                    let bit = (id_shifted & 1) != 0;
                    let rw = if bit { xxrw1 } else { xxrw0 };
                    self.b_instr(builder, (rw, rw, 1isize.into(), 1isize.into()).into())?;
                    if level == 0 {
                        // if last stage then jump to routine.
                        self.b_instr(
                            builder,
                            (
                                xxmv,
                                xxmv,
                                self.jump.clone().into(),
                                self.jump.clone().into(),
                            )
                                .into(),
                        )?;
                    } else {
                        // if not last bit then jump to state in next stage.
                        let label: Label =
                            format!("{}_putdata_{1}_{2:01$b}", self.name, level, id_shifted >> 1)
                                .into();
                        self.b_instr(
                            builder,
                            (xxmv, xxmv, label.clone().into(), label.clone().into()).into(),
                        )?;
                    }
                }
            }
            values = values.chunks(2).map(|v| v[0] | v[1]).collect::<Vec<_>>();
        }
        Ok(())
    }

    pub fn install_data<Builder, Instr>(self, builder: &mut Builder)
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
        MinInfRel<Label>: From<Label>,
        <Builder as MinInfLabelTrait<Label>>::Error: Debug,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
    {
        self.try_install_data(builder).unwrap();
    }
}

// IndirectJumpHandler

#[derive(Clone, Debug, thiserror::Error)]
pub enum IndirectJumpHandlerError<LAE, BAE> {
    #[error("IndirectJumpHandler {0}: JumpBits over usize length")]
    JumpBitsOverLength(String),
    #[error("IndirectJumpHandler {0}: JumpBits too small to hold {1} jumps")]
    JumpBitsTooSmall(String, usize),
    #[error("IndirectJumpHandler {0}: No jumps")]
    NoJumps(String),
    #[error("IndirectJumpHandler {0}: LabelError {1}")]
    LabelError(String, LAE),
    #[error("IndirectJumpHandler {0}: BuilderError {1}")]
    BuilderError(String, BAE),
}

#[derive(Clone, Debug)]
pub struct IndirectJumpHandler<Label> {
    name: Label,
    labels: Vec<Label>,
    // temp_buffer - if true then temp_buffer else mem_address.
    temp_buffer: bool,
}

impl<Label> IndirectJumpHandler<Label>
where
    Label: Clone + std::fmt::Display + From<String>,
    MinInfRel<Label>: From<Label>,
{
    pub fn new<I: IntoIterator<Item = Label>>(name: &str, labels: I, temp_buffer: bool) -> Self {
        Self {
            name: name.to_string().into(),
            labels: labels.into_iter().collect(),
            temp_buffer,
        }
    }
    pub fn new_l<L, I: IntoIterator<Item = Label>>(name: L, labels: I, temp_buffer: bool) -> Self
    where
        Label: From<L>,
    {
        Self {
            name: name.into(),
            labels: labels.into_iter().collect(),
            temp_buffer,
        }
    }

    pub fn name(&self) -> &Label {
        &self.name
    }

    pub fn labels(&self) -> &[Label] {
        &self.labels
    }

    pub fn temp_buffer(&self) -> bool {
        self.temp_buffer
    }

    pub fn ind_jump(&self) -> Label {
        format!("{}_indjump", self.name).into()
    }

    #[inline]
    fn b_label<Builder, Instr, L>(
        &self,
        builder: &mut Builder,
        label: L,
    ) -> Result<
        (),
        IndirectJumpHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        L: Clone + Debug,
        Label: From<L>,
    {
        builder
            .try_add_label(label)
            .map_err(|e| IndirectJumpHandlerError::LabelError(self.name.to_string(), e))
    }

    #[inline]
    fn b_instr<Builder, Instr>(
        &self,
        builder: &mut Builder,
        instr: Instr,
    ) -> Result<
        (),
        IndirectJumpHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
    {
        builder
            .try_add_instr(instr)
            .map_err(|e| IndirectJumpHandlerError::BuilderError(self.name.to_string(), e))
    }

    pub fn try_install_jump<Builder, Instr>(
        self,
        jump_bits: Option<usize>,
        builder: &mut Builder,
    ) -> Result<
        (),
        IndirectJumpHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, Instr>>::Error,
        >,
    >
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
        MinInfRel<Label>: From<Label>,
    {
        let jump_bits = jump_bits.unwrap_or(calc_log_bits(self.labels.len()));
        if !(jump_bits <= (usize::BITS as usize)) {
            return Err(IndirectJumpHandlerError::JumpBitsOverLength(
                self.name.to_string(),
            ));
        }
        if !((1usize << jump_bits) >= self.labels.len()) {
            return Err(IndirectJumpHandlerError::JumpBitsTooSmall(
                self.name.to_string(),
                self.labels.len(),
            ));
        }
        if self.labels.is_empty() {
            return Err(IndirectJumpHandlerError::NoJumps(self.name.to_string()));
        }
        assert!(jump_bits <= (usize::BITS as usize));
        assert!((1usize << jump_bits) >= self.labels.len());
        assert!(!self.labels.is_empty());
        self.b_label(builder, format!("{}_indjump", self.name))?;
        if jump_bits == 0 {
            self.b_instr(
                builder,
                (
                    MINF_MR,
                    MINF_MR,
                    self.labels[0].clone().into(),
                    self.labels[0].clone().into(),
                )
                    .into(),
            )?;
            return Ok(());
        }
        let (xxrw0, xxb) = if self.temp_buffer {
            (MINF_TBRW0, MINF_TBB)
        } else {
            (MINF_MARW0, MINF_MAB)
        };
        let label_num = self.labels.len();
        self.b_instr(builder, (xxb, xxb, 1isize.into(), 1isize.into()).into())?;
        for b in (0..jump_bits).rev() {
            for id_shifted in 0..((label_num + ((1 << (b + 1)) - 1)) >> (b + 1)) {
                let id = id_shifted << (b + 1);
                let level = jump_bits - b - 1;
                let root_name =
                    format!("{}_indjump_id_{1}_{2:01$b}", self.name, level, id_shifted).into();
                self.b_label(builder, root_name)?;
                self.b_instr(builder, (xxrw0, xxrw0, 1isize.into(), 1isize.into()).into())?;
                let label_num_shifted_2 = (label_num + ((1 << b) - 1)) >> b;
                if b != 0 {
                    let child0_name: Label = format!(
                        "{}_indjump_id_{1}_{2:01$b}",
                        self.name,
                        level + 1,
                        (id_shifted << 1)
                    )
                    .into();
                    let child1_name = if (id_shifted << 1) + 1 < label_num_shifted_2 {
                        format!(
                            "{}_indjump_id_{1}_{2:01$b}",
                            self.name,
                            level + 1,
                            (id_shifted << 1) + 1
                        )
                        .into()
                    } else {
                        child0_name.clone()
                    };
                    self.b_instr(
                        builder,
                        (xxb, xxb, child0_name.into(), child1_name.into()).into(),
                    )?;
                } else {
                    let next_label = if id + 1 < label_num {
                        self.labels[id + 1].clone()
                    } else {
                        self.labels[id].clone()
                    };
                    self.b_instr(
                        builder,
                        (
                            MINF_MR,
                            MINF_MR,
                            self.labels[id].clone().into(),
                            next_label.into(),
                        )
                            .into(),
                    )?;
                }
            }
        }
        Ok(())
    }

    pub fn install_jump<Builder, Instr>(self, jump_bits: Option<usize>, builder: &mut Builder)
    where
        Builder: MinInfBuilderTrait<Label, Instr> + MinInfLabelTrait<Label>,
        Instr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
        MinInfRel<Label>: From<Label>,
        <Builder as MinInfLabelTrait<Label>>::Error: Debug,
        <Builder as MinInfBuilderTrait<Label, Instr>>::Error: Debug,
    {
        self.try_install_jump(jump_bits, builder).unwrap();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LongDataSet {
    chunks64: Vec<u64>,
    chunk32: Option<u32>,
    chunk16: Option<u16>,
    chunk8: Option<u8>,
    chunk4: Option<u8>,
    chunkx: Option<(u8, u8)>, // (data, bits)
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum LongDataSetConvertError {
    #[error("LastBits out of range (0..8)")]
    LastBitsOutOfRange,
}

impl TryFrom<(&[u8], u8, u8)> for LongDataSet {
    type Error = LongDataSetConvertError;

    fn try_from((data, last, last_bits): (&[u8], u8, u8)) -> Result<Self, Self::Error> {
        if last_bits > 7 {
            return Err(LongDataSetConvertError::LastBitsOutOfRange);
        }
        let last = last & ((1u8 << last_bits) - 1);
        let len = data.len();
        let len8 = len & !7;
        Ok(Self {
            chunks64: data[0..len8]
                .chunks(8)
                .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
                .collect(),
            chunk32: if (len & 4) != 0 {
                Some(u32::from_le_bytes(
                    data[len8..(len & !3)].try_into().unwrap(),
                ))
            } else {
                None
            },
            chunk16: if (len & 2) != 0 {
                Some(u16::from_le_bytes(
                    data[(len & !3)..(len & !1)].try_into().unwrap(),
                ))
            } else {
                None
            },
            chunk8: if (len & 1) != 0 {
                Some(data[len & !1])
            } else {
                None
            },
            chunk4: if last_bits >= 4 {
                Some(last & 15)
            } else {
                None
            },
            chunkx: if (last_bits & 3) != 0 {
                Some((last >> (last_bits & 4), (last_bits & 3)))
            } else {
                None
            },
        })
    }
}

// TODO: use direct jump in return to avoid external jumps between routines.

#[derive(Clone, Debug, thiserror::Error)]
pub enum LongDataHandlerSimpleError {
    #[error("LongDataHandler {0}: Label {1} already exists")]
    LabelAlreadyExists(String, String),
    #[error("LongDataHandler {0}: Conversion: {1}")]
    Conversion(String, LongDataSetConvertError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LongDataPlace<Label, ParentPlace> {
    DataSet(Label, usize),
    Parent(ParentPlace),
    ParentChunkXBits(u64, u8),
}

#[derive(Clone, Debug)]
pub struct LongDataHandler<Label> {
    name: Label,
    temp_buffer: bool,
    per_bits: usize,
    chunk64bits: HashMap<u64, Vec<(Label, usize)>>,
    chunk32bits: HashMap<u32, Vec<LongDataPlace<Label, (u64, bool)>>>,
    chunk16bits: HashMap<u16, Vec<LongDataPlace<Label, (u32, bool)>>>,
    chunk8bits: HashMap<u8, Vec<LongDataPlace<Label, (u16, bool)>>>,
    chunk4bits: HashMap<u8, Vec<LongDataPlace<Label, (u8, bool)>>>,
    chunkxbits: HashMap<(u64, u8), Vec<(Label, usize)>>,
    datas: HashMap<Label, (LongDataSet, Label)>,
}

impl<Label> LongDataHandler<Label>
where
    Label: Clone + std::fmt::Display + From<String> + PartialEq + Eq + std::hash::Hash,
{
    pub fn new(name: &str, temp_buffer: bool, per_bits: usize) -> Self {
        assert!(1 <= per_bits);
        Self {
            name: name.to_string().into(),
            temp_buffer,
            per_bits,
            chunk64bits: HashMap::new(),
            chunk32bits: HashMap::new(),
            chunk16bits: HashMap::new(),
            chunk8bits: HashMap::new(),
            chunk4bits: HashMap::new(),
            chunkxbits: HashMap::new(),
            datas: HashMap::new(),
        }
    }
    pub fn new_l<L>(name: L, temp_buffer: bool, per_bits: usize) -> Self
    where
        Label: From<L>,
    {
        assert!(1 <= per_bits);
        Self {
            name: name.into(),
            temp_buffer,
            per_bits,
            chunk64bits: HashMap::new(),
            chunk32bits: HashMap::new(),
            chunk16bits: HashMap::new(),
            chunk8bits: HashMap::new(),
            chunk4bits: HashMap::new(),
            chunkxbits: HashMap::new(),
            datas: HashMap::new(),
        }
    }

    pub fn temp_buffer(&self) -> bool {
        self.temp_buffer
    }

    pub fn per_bits(&self) -> usize {
        self.per_bits
    }

    // data in form: (data_bytes, data_bits, bits_number)
    pub fn try_add_data<L>(
        &mut self,
        label: L,
        data: (&[u8], u8, u8),
        jump: Label,
    ) -> Result<(), LongDataHandlerSimpleError>
    where
        Label: From<L>,
    {
        let label = label.into();
        if self.datas.contains_key(&label) {
            return Err(LongDataHandlerSimpleError::LabelAlreadyExists(
                self.name.to_string(),
                label.to_string(),
            ));
        }
        self.datas.insert(
            label,
            (
                data.try_into().map_err(|e| {
                    LongDataHandlerSimpleError::Conversion(self.name.to_string(), e)
                })?,
                jump,
            ),
        );
        // TODO: update structure
        Ok(())
    }

    pub fn add_data<L>(&mut self, label: L, data: (&[u8], u8, u8), jump: Label)
    where
        Label: From<L>,
    {
        self.try_add_data(label, data, jump).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_long_data_set() {
        let empty_u8 = Vec::<u8>::new();
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: None,
                chunk4: None,
                chunkx: None,
            }),
            LongDataSet::try_from((empty_u8.as_slice(), 0u8, 0u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: None,
                chunk4: None,
                chunkx: Some((1, 2)),
            }),
            LongDataSet::try_from((empty_u8.as_slice(), 1u8, 2u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: None,
                chunk4: None,
                chunkx: Some((2, 2)),
            }),
            LongDataSet::try_from((empty_u8.as_slice(), 2u8, 2u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: None,
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((empty_u8.as_slice(), 6u8, 3u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: None,
                chunk4: Some(13),
                chunkx: Some((5, 3)),
            }),
            LongDataSet::try_from((empty_u8.as_slice(), 0x5du8, 7u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((&[0x3a][..], 6u8, 3u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: None,
                chunk16: Some(0xbb11),
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((&[0x11, 0xbb, 0x3a][..], 6u8, 3u8)).map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: Some(0xe60da1ba),
                chunk16: Some(0xbb11),
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((&[0xba, 0xa1, 0xd, 0xe6, 0x11, 0xbb, 0x3a][..], 6u8, 3u8))
                .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: Some(0xe60da1ba),
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((&[0xba, 0xa1, 0xd, 0xe6, 0x3a][..], 6u8, 3u8))
                .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: Some(0xe60da1ba),
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: None,
            }),
            LongDataSet::try_from((&[0xba, 0xa1, 0xd, 0xe6, 0x3a][..], 0u8, 0u8))
                .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![],
                chunk32: Some(0xe60da1ba),
                chunk16: None,
                chunk8: None,
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((&[0xba, 0xa1, 0xd, 0xe6][..], 6u8, 3u8))
                .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![0xd03c41ebea4531da],
                chunk32: Some(0xe60da1ba),
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((
                &[
                    0xda, 0x31, 0x45, 0xea, 0xeb, 0x41, 0x3c, 0xd0, 0xba, 0xa1, 0xd, 0xe6, 0x3a
                ][..],
                6u8,
                3u8
            ))
            .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![0xd0da41ebcc4531aa, 0xd03c41ebea4531da],
                chunk32: Some(0xe60da1ba),
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: None,
                chunkx: Some((6, 3)),
            }),
            LongDataSet::try_from((
                &[
                    0xaa, 0x31, 0x45, 0xcc, 0xeb, 0x41, 0xda, 0xd0, 0xda, 0x31, 0x45, 0xea, 0xeb,
                    0x41, 0x3c, 0xd0, 0xba, 0xa1, 0xd, 0xe6, 0x3a
                ][..],
                6u8,
                3u8
            ))
            .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![0xd0da41ebcc4531aa, 0xd03c41ebea4531da],
                chunk32: None,
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: Some(13),
                chunkx: None,
            }),
            LongDataSet::try_from((
                &[
                    0xaa, 0x31, 0x45, 0xcc, 0xeb, 0x41, 0xda, 0xd0, 0xda, 0x31, 0x45, 0xea, 0xeb,
                    0x41, 0x3c, 0xd0, 0x3a
                ][..],
                0xdu8,
                4u8
            ))
            .map_err(|e| e.to_string())
        );
        assert_eq!(
            Ok(LongDataSet {
                chunks64: vec![0x0807060504030201, 0xd0da41ebcc4531aa, 0xd03c41ebea4531da],
                chunk32: None,
                chunk16: None,
                chunk8: Some(0x3a),
                chunk4: Some(13),
                chunkx: None,
            }),
            LongDataSet::try_from((
                &[
                    1, 2, 3, 4, 5, 6, 7, 8, 0xaa, 0x31, 0x45, 0xcc, 0xeb, 0x41, 0xda, 0xd0, 0xda,
                    0x31, 0x45, 0xea, 0xeb, 0x41, 0x3c, 0xd0, 0x3a
                ][..],
                0xdu8,
                4u8
            ))
            .map_err(|e| e.to_string())
        );
    }
}
