use crate::builder::*;
use crate::*;

use gate_calc_log_bits::*;
use std::collections::HashMap;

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
    #[error("RoutineHandler {0}: Label {1} already exists")]
    LabelAlreadyExists(String, String),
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

    pub fn try_jump_to_call(
        &mut self,
        label_name: &str,
    ) -> Result<String, RoutineHandlerSimpleError> {
        if let Some(id) = self.label_map.get(label_name) {
            Ok(format!("{}_putret_x_{:b}", self.name, id).into())
        } else {
            return Err(RoutineHandlerSimpleError::LabelAlreadyExists(
                self.name.to_string(),
                label_name.to_string(),
            ));
        }
    }

    pub fn jump_to_return(&self) -> String {
        format!("{}_return", self.name)
    }

    // Install routines to process return mem_address or temp_buffer in backward.
    // Return id used to determine return state will be stored before
    // current positon of MA/TB. Return id will be read in forward direction.
    // After reading return id MA/TB will be after return_address.
    fn try_install_return_backward<Builder, Instr>(
        self,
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
        self.try_install_put_return(return_bits, builder)?;
        self.try_install_return_return_backward(return_bits, builder)
    }

    // Install routines to process return for mem_address or temp_buffer in forward.
    // Return id used to determine return state will be stored after
    // current positon of MA/TB. Return id will be read in backward direction.
    // After reading return id MA/TB address will be before return_address.
    fn try_install_return_forward<Builder, Instr>(
        self,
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
        self.try_install_put_return(return_bits, builder)?;
        self.try_install_return_return_forward(return_bits, builder)
    }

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
        if !self.forward {
            self.try_install_return_backward(return_bits, builder)
        } else {
            self.try_install_return_forward(return_bits, builder)
        }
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
        assert!(!self.label_map.is_empty());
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
            builder
                .try_add_label(label)
                .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
            builder
                .try_add_instr(
                    (
                        MINF_MR,
                        MINF_MR,
                        self.name.clone().into(),
                        self.name.clone().into(),
                    )
                        .into(),
                )
                .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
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
                builder
                    .try_add_label(label)
                    .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
                let bit = (id_shifted & 1) != 0;
                let rw = if bit { xxrw1 } else { xxrw0 };
                if b + 1 == return_bits {
                    // if last stage then jump to routine.
                    builder
                        .try_add_instr((rw, rw, 1isize.into(), 1isize.into()).into())
                        .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
                    builder
                        .try_add_instr(
                            (xxb, xxb, self.name.clone().into(), self.name.clone().into()).into(),
                        )
                        .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
                } else {
                    // if not last bit then jump to state in next stage.
                    let label: Label = if level != return_bits {
                        format!("{}_putret_{1}_{2:01$b}", self.name, level, id_shifted >> 1)
                    } else {
                        format!("{}_putret_x_{:b}", self.name, id_shifted)
                    }
                    .into();
                    builder
                        .try_add_instr((rw, rw, 1isize.into(), 1isize.into()).into())
                        .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
                    builder
                        .try_add_instr((xxb, xxb, label.clone().into(), label.into()).into())
                        .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
                }
            }
        }
        Ok(())
    }

    fn try_install_return_return_backward<Builder, Instr>(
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
        assert!(!self.label_map.is_empty());
        builder
            .try_add_label(format!("{}_return", self.name))
            .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
        if return_bits == 0 {
            builder
                .try_add_instr(
                    (
                        MINF_MR,
                        MINF_MR,
                        self.labels[0].clone().into(),
                        self.labels[0].clone().into(),
                    )
                        .into(),
                )
                .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
            return Ok(());
        }
        let (xxrf, xxb) = if self.temp_buffer {
            (MINF_TBRF, MINF_TBB)
        } else {
            (MINF_MARF, MINF_MAB)
        };
        let label_num = self.label_map.len();
        builder
            .try_add_instr((xxrf, xxrf, 1isize.into(), 1isize.into()).into())
            .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
        builder
            .try_add_instr((xxrf, xxrf, 1isize.into(), 1isize.into()).into())
            .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
        for b in (0..return_bits).rev() {
            // id_shifted - shifted id by (b + 1) bits right.
            for id_shifted in 0..((label_num + ((1 << (b + 1)) - 1)) >> (b + 1)) {
                let id = id_shifted << (b + 1);
                // level - reversed bit
                let level = return_bits - b - 1;
                let root_name = format!("{}_return_id_{1}_{2:01$b}", self.name, level, id_shifted);
                builder
                    .try_add_label(root_name.into())
                    .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
                let label_num_shifted_2 = (label_num + ((1 << b) - 1)) >> b;
                if b != 0 {
                    // if not last stage then jump to next state in next stage.
                    let child0_name: Label = format!(
                        "{}_return_id_{1}_{2:01$b}",
                        self.name,
                        level + 1,
                        (id_shifted << 1)
                    )
                    .into();
                    if (id_shifted << 1) + 1 < label_num_shifted_2 {
                        let child1_name: Label = format!(
                            "{}_return_id_{1}_{2:01$b}",
                            self.name,
                            level + 1,
                            (id_shifted << 1) + 1
                        )
                        .into();
                        builder
                            .try_add_instr(
                                (
                                    xxrf,
                                    xxrf,
                                    child0_name.clone().into(),
                                    child1_name.clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    } else {
                        builder
                            .try_add_instr(
                                (
                                    xxrf,
                                    xxrf,
                                    child0_name.clone().into(),
                                    child0_name.clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    }
                } else {
                    if id + 1 < label_num {
                        builder
                            .try_add_instr(
                                (
                                    xxb,
                                    xxb,
                                    self.labels[id].clone().into(),
                                    self.labels[id + 1].clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    } else {
                        builder
                            .try_add_instr(
                                (
                                    xxb,
                                    xxb,
                                    self.labels[id].clone().into(),
                                    self.labels[id].clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    }
                }
            }
        }
        Ok(())
    }

    fn try_install_return_return_forward<Builder, Instr>(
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
        assert!(!self.label_map.is_empty());
        builder
            .try_add_label(format!("{}_return", self.name))
            .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
        if return_bits == 0 {
            builder
                .try_add_instr(
                    (
                        MINF_MR,
                        MINF_MR,
                        self.labels[0].clone().into(),
                        self.labels[0].clone().into(),
                    )
                        .into(),
                )
                .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
            return Ok(());
        }
        let (xxr, xxb) = if self.temp_buffer {
            (MINF_TBR, MINF_TBB)
        } else {
            (MINF_MAR, MINF_MAB)
        };
        let label_num = self.label_map.len();
        builder
            .try_add_instr((xxb, xxb, 1isize.into(), 1isize.into()).into())
            .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
        for b in (0..return_bits).rev() {
            for id_shifted in 0..((label_num + ((1 << (b + 1)) - 1)) >> (b + 1)) {
                let id = id_shifted << (b + 1);
                let level = return_bits - b - 1;
                let root_name =
                    format!("{}_return_id_{1}_{2:01$b}", self.name, level, id_shifted).into();
                builder
                    .try_add_label(root_name)
                    .map_err(|e| RoutineHandlerError::LabelError(self.name.to_string(), e))?;
                builder
                    .try_add_instr((xxr, xxr, 1isize.into(), 1isize.into()).into())
                    .map_err(|e| RoutineHandlerError::BuilderError(self.name.to_string(), e))?;
                let label_num_shifted_2 = (label_num + ((1 << b) - 1)) >> b;
                if b != 0 {
                    let child0_name: Label = format!(
                        "{}_return_id_{1}_{2:01$b}",
                        self.name,
                        level + 1,
                        (id_shifted << 1)
                    )
                    .into();
                    if (id_shifted << 1) + 1 < label_num_shifted_2 {
                        let child1_name: Label = format!(
                            "{}_return_id_{1}_{2:01$b}",
                            self.name,
                            level + 1,
                            (id_shifted << 1) + 1
                        )
                        .into();
                        builder
                            .try_add_instr(
                                (xxb, xxb, child0_name.into(), child1_name.into()).into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    } else {
                        builder
                            .try_add_instr(
                                (
                                    xxb,
                                    xxb,
                                    child0_name.clone().into(),
                                    child0_name.clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    }
                } else {
                    if id + 1 < label_num {
                        builder
                            .try_add_instr(
                                (
                                    MINF_MR,
                                    MINF_MR,
                                    self.labels[id].clone().into(),
                                    self.labels[id + 1].clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    } else {
                        builder
                            .try_add_instr(
                                (
                                    MINF_MR,
                                    MINF_MR,
                                    self.labels[id].clone().into(),
                                    self.labels[id].clone().into(),
                                )
                                    .into(),
                            )
                            .map_err(|e| {
                                RoutineHandlerError::BuilderError(self.name.to_string(), e)
                            })?;
                    }
                }
            }
        }
        Ok(())
    }
}
