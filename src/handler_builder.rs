use crate::builder::*;
use crate::handler::*;
use crate::*;

use std::collections::BTreeMap;

// TODO: Add ability to call to other builders - routine builders.
// TODO: Add recursion - call same routine.

// CE - call error type
#[derive(Clone, Debug, thiserror::Error)]
pub enum HandlerBuilderError<CE> {
    #[error("BuilderHandler: Routine {0} already exists")]
    RoutineAlreadyExists(String),
    #[error("BuilderHandler: Routine {0} not found")]
    RoutineNotFound(String),
    #[error("BuilderHandler: CallError: {0}")]
    RoutineCall(CE),
}

pub struct HandlerBuilder<Builder, Label, Instr, PutInstr> {
    pub b: Builder,
    routine_map: BTreeMap<String, (RoutineHandler<Label>, Builder)>,
    ma_return_bits: Option<usize>,
    tb_return_bits: Option<usize>,
    _phpi: std::marker::PhantomData<PutInstr>,
    _phi: std::marker::PhantomData<Instr>,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum HandlerBuilderSkipError<BAE> {
    #[error("HandlerBuilder: No return bits set")]
    NoReturnBitsSet,
    #[error("HandlerBuilder: BuilderError {0}")]
    BuilderError(#[from] BAE),
}

impl<Builder, Label, Instr, PutInstr> HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Label: Clone + From<Label> + From<String> + std::fmt::Display,
    MinInfRel<Label>: From<Label>,
{
    pub fn new(b: Builder, ma_return_bits: Option<usize>, tb_return_bits: Option<usize>) -> Self {
        Self {
            b,
            routine_map: BTreeMap::new(),
            ma_return_bits,
            tb_return_bits,
            _phpi: std::marker::PhantomData,
            _phi: std::marker::PhantomData,
        }
    }

    pub fn new_1(b: Builder, return_bits: Option<usize>) -> Self {
        Self {
            b,
            routine_map: BTreeMap::new(),
            ma_return_bits: return_bits,
            tb_return_bits: return_bits,
            _phpi: std::marker::PhantomData,
            _phi: std::marker::PhantomData,
        }
    }

    pub fn ma_return_bits(&self) -> Option<usize> {
        self.ma_return_bits
    }

    pub fn tb_return_bits(&self) -> Option<usize> {
        self.tb_return_bits
    }

    pub fn try_add_routine(
        &mut self,
        name: &str,
        temp_buffer: bool,
        rb: Builder,
    ) -> Result<(), HandlerBuilderError<()>> {
        if self.routine_map.contains_key(name) {
            return Err(HandlerBuilderError::RoutineAlreadyExists(name.to_string()));
        }
        let rh = RoutineHandler::new(name, temp_buffer, true);
        self.routine_map.insert(name.to_string(), (rh, rb));
        Ok(())
    }

    pub fn add_routine(&mut self, name: &str, temp_buffer: bool, rb: Builder) {
        self.try_add_routine(name, temp_buffer, rb).unwrap();
    }

    pub fn try_add_routine_l<L: Clone>(
        &mut self,
        name: L,
        temp_buffer: bool,
        rb: Builder,
    ) -> Result<(), HandlerBuilderError<()>>
    where
        Label: From<L>,
    {
        let name_s = Label::from(name.clone()).to_string();
        if self.routine_map.contains_key(&name_s) {
            return Err(HandlerBuilderError::RoutineAlreadyExists(name_s.clone()));
        }
        let rh = RoutineHandler::new_l(name, temp_buffer, true);
        self.routine_map.insert(name_s, (rh, rb));
        Ok(())
    }

    pub fn add_routine_l<L: Clone>(&mut self, name: L, temp_buffer: bool, rb: Builder)
    where
        Label: From<L>,
    {
        self.try_add_routine_l(name, temp_buffer, rb).unwrap();
    }

    pub fn try_add_routine_ll(
        &mut self,
        name: Label,
        temp_buffer: bool,
        rb: Builder,
    ) -> Result<(), HandlerBuilderError<()>> {
        let name_s = name.clone().to_string();
        if self.routine_map.contains_key(&name_s) {
            return Err(HandlerBuilderError::RoutineAlreadyExists(name_s.clone()));
        }
        let rh = RoutineHandler::new_l(name, temp_buffer, true);
        self.routine_map.insert(name_s, (rh, rb));
        Ok(())
    }

    pub fn add_routine_ll(&mut self, name: Label, temp_buffer: bool, rb: Builder) {
        self.try_add_routine_ll(name, temp_buffer, rb).unwrap();
    }

    pub fn has_routine(&self, name: &str) -> bool {
        self.routine_map.contains_key(name)
    }

    pub fn rho(&self, name: &str) -> Option<&RoutineHandler<Label>> {
        self.routine_map.get(name).map(|(rh, _)| rh)
    }
    pub fn rh(&self, name: &str) -> &RoutineHandler<Label> {
        self.routine_map.get(name).map(|(rh, _)| rh).unwrap()
    }
    pub fn rho_mut(&mut self, name: &str) -> Option<&mut RoutineHandler<Label>> {
        self.routine_map.get_mut(name).map(|(rh, _)| rh)
    }
    pub fn rh_mut(&mut self, name: &str) -> &mut RoutineHandler<Label> {
        self.routine_map.get_mut(name).map(|(rh, _)| rh).unwrap()
    }
}

impl<Builder, Label, Instr, PutInstr> HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfBuilderTrait<Label, PutInstr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    PutInstr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
{
    fn rh_mut_helper(
        &mut self,
        name: &str,
    ) -> Result<
        (&mut Builder, &mut RoutineHandler<Label>),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    > {
        if let Some((rh, _)) = self.routine_map.get_mut(name) {
            Ok((&mut self.b, rh))
        } else {
            Err(HandlerBuilderError::RoutineNotFound(name.to_string()))
        }
    }

    pub fn try_call_01(
        &mut self,
        name: &str,
        func: MinInfFunc,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    > {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call_01(rh, b, func).map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    pub fn try_call(
        &mut self,
        name: &str,
        func_fr0: MinInfFunc,
        func_fr1: MinInfFunc,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    > {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call(rh, b, func_fr0, func_fr1).map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    pub fn try_call_fr0_01<IntoRel>(
        &mut self,
        name: &str,
        func: MinInfFunc,
        rel: IntoRel,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    >
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call_fr0_01(rh, b, func, rel).map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    pub fn try_call_fr0<IntoRel>(
        &mut self,
        name: &str,
        func_fr0: MinInfFunc,
        func_fr1: MinInfFunc,
        rel: IntoRel,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    >
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call_fr0(rh, b, func_fr0, func_fr1, rel)
            .map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    pub fn try_call_fr1_01<IntoRel>(
        &mut self,
        name: &str,
        func: MinInfFunc,
        rel: IntoRel,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    >
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call_fr1_01(rh, b, func, rel).map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    pub fn try_call_fr1<IntoRel>(
        &mut self,
        name: &str,
        func_fr0: MinInfFunc,
        func_fr1: MinInfFunc,
        rel: IntoRel,
    ) -> Result<
        (),
        HandlerBuilderError<
            RoutineHandlerError<
                <Builder as MinInfLabelTrait<Label>>::Error,
                <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
            >,
        >,
    >
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        let (b, rh) = self.rh_mut_helper(name)?;
        try_routine_call_fr1(rh, b, func_fr0, func_fr1, rel)
            .map_err(|e| HandlerBuilderError::RoutineCall(e))
    }

    #[inline]
    fn b_instr<I>(
        &mut self,
        instr: I,
    ) -> Result<(), HandlerBuilderSkipError<<Builder as MinInfBuilderTrait<Label, PutInstr>>::Error>>
    where
        PutInstr: From<I>,
    {
        Ok(self.b.try_add_instr(instr)?)
    }

    pub fn try_skip_ret(
        &mut self,
        temp_buffer: bool,
    ) -> Result<(), HandlerBuilderSkipError<<Builder as MinInfBuilderTrait<Label, PutInstr>>::Error>>
    {
        if temp_buffer {
            if let Some(tb_return_bits) = self.tb_return_bits {
                for _ in 0..tb_return_bits {
                    self.b_instr((MINF_TBRF, MINF_TBRF, 1isize.into(), 1isize.into()))?;
                }
            } else {
                return Err(HandlerBuilderSkipError::NoReturnBitsSet);
            }
        } else {
            if let Some(ma_return_bits) = self.ma_return_bits {
                for _ in 0..ma_return_bits {
                    self.b_instr((MINF_MARF, MINF_MARF, 1isize.into(), 1isize.into()))?;
                }
            } else {
                return Err(HandlerBuilderSkipError::NoReturnBitsSet);
            }
        }
        Ok(())
    }

    pub fn try_back_ret(
        &mut self,
        temp_buffer: bool,
    ) -> Result<(), HandlerBuilderSkipError<<Builder as MinInfBuilderTrait<Label, PutInstr>>::Error>>
    {
        if temp_buffer {
            if let Some(tb_return_bits) = self.tb_return_bits {
                for _ in 0..tb_return_bits {
                    self.b_instr((MINF_TBB, MINF_TBB, 1isize.into(), 1isize.into()))?;
                }
            } else {
                return Err(HandlerBuilderSkipError::NoReturnBitsSet);
            }
        } else {
            if let Some(ma_return_bits) = self.ma_return_bits {
                for _ in 0..ma_return_bits {
                    self.b_instr((MINF_MAB, MINF_MAB, 1isize.into(), 1isize.into()))?;
                }
            } else {
                return Err(HandlerBuilderSkipError::NoReturnBitsSet);
            }
        }
        Ok(())
    }
}

impl<Builder, Label, Instr, PutInstr> HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfBuilderTrait<Label, PutInstr> + MinInfLabelTrait<Label>,
    Label: Clone + std::fmt::Display + From<String>,
    PutInstr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    MinInfRel<Label>: From<Label>,
    <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error: Debug,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
{
    pub fn call_01(&mut self, name: &str, func: MinInfFunc) {
        self.try_call_01(name, func).unwrap();
    }

    pub fn call(&mut self, name: &str, func_fr0: MinInfFunc, func_fr1: MinInfFunc) {
        self.try_call(name, func_fr0, func_fr1).unwrap();
    }

    pub fn call_fr0_01<IntoRel>(&mut self, name: &str, func: MinInfFunc, rel: IntoRel)
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        self.try_call_fr0_01(name, func, rel).unwrap();
    }

    pub fn call_fr0<IntoRel>(
        &mut self,
        name: &str,
        func_fr0: MinInfFunc,
        func_fr1: MinInfFunc,
        rel: IntoRel,
    ) where
        PutInstr: From<(MinInfFunc, MinInfFunc, Label, IntoRel)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        self.try_call_fr0(name, func_fr0, func_fr1, rel).unwrap();
    }

    pub fn call_fr1_01<IntoRel>(&mut self, name: &str, func: MinInfFunc, rel: IntoRel)
    where
        PutInstr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        self.try_call_fr1_01(name, func, rel).unwrap();
    }

    pub fn call_fr1<IntoRel>(
        &mut self,
        name: &str,
        func_fr0: MinInfFunc,
        func_fr1: MinInfFunc,
        rel: IntoRel,
    ) where
        PutInstr: From<(MinInfFunc, MinInfFunc, IntoRel, Label)>,
        MinInfRel<Label>: From<IntoRel>,
    {
        self.try_call_fr1(name, func_fr0, func_fr1, rel).unwrap();
    }

    pub fn skip_ret(&mut self, temp_buffer: bool) {
        self.try_skip_ret(temp_buffer).unwrap();
    }
    pub fn back_ret(&mut self, temp_buffer: bool) {
        self.try_back_ret(temp_buffer).unwrap();
    }
}

impl<Builder, Label, Instr, PutInstr> MinInfLabelTrait<Label>
    for HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfLabelTrait<Label>,
{
    type Error = <Builder as MinInfLabelTrait<Label>>::Error;
    fn try_add_label<L: Clone + Debug>(&mut self, label: L) -> Result<(), Self::Error>
    where
        Label: From<L>,
    {
        self.b.try_add_label(label)
    }
    fn get_label_map(&self) -> &BTreeMap<Label, usize> {
        self.b.get_label_map()
    }
}

impl<Builder, Label, Instr, PutInstr> MinInfBuilderTrait<Label, PutInstr>
    for HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfBuilderTrait<Label, PutInstr>,
{
    type Error = <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error;
    fn try_add_instr<I>(&mut self, instr: I) -> Result<(), Self::Error>
    where
        PutInstr: From<I>,
    {
        self.b.try_add_instr(instr)
    }
}

impl<'a, Builder, Label, Instr, PutInstr> MinInfCodeTrait<Label, Instr>
    for HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfCodeTrait<Label, Instr>,
{
    fn get_code(&self) -> &Vec<Instr> {
        self.b.get_code()
    }
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum HandlerBuilderToCodeError<E1, E2, E3> {
    #[error("ToCode: {0}")]
    ToCode(E1),
    #[error("RH: {0}")]
    RoutineHandler(E2),
    #[error("Join {0}: {1}")]
    Join(String, E3),
}

impl<Builder, Label, Instr, PutInstr> MinInfToCodeTrait<Label, MinInfInstr>
    for HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Label: Clone + From<String>,
    Label: std::fmt::Display,
    MinInfRel<Label>: From<Label>,
    Builder: MinInfToCodeTrait<Label, MinInfInstr>
        + MinInfBuilderTrait<Label, PutInstr>
        + MinInfLabelTrait<Label>,
    PutInstr: From<(MinInfFunc, MinInfFunc, MinInfRel<Label>, MinInfRel<Label>)>,
    <Builder as MinInfLabelTrait<Label>>::Error: Debug,
    <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error: Debug,
    Builder: MinInfJoinTrait,
{
    type Error = HandlerBuilderToCodeError<
        <Builder as MinInfToCodeTrait<Label, MinInfInstr>>::Error,
        RoutineHandlerError<
            <Builder as MinInfLabelTrait<Label>>::Error,
            <Builder as MinInfBuilderTrait<Label, PutInstr>>::Error,
        >,
        <Builder as MinInfJoinTrait>::Error,
    >;

    fn try_to_code(mut self) -> Result<(Vec<MinInfInstr>, Vec<(Label, usize)>), Self::Error> {
        let mut rbs = vec![];
        for (_, (rh, rb)) in self.routine_map {
            let name = rh.name().clone().to_string();
            let rbits = if rh.temp_buffer() {
                self.tb_return_bits
            } else {
                self.ma_return_bits
            };
            rh.try_install(rbits, &mut self.b)
                .map_err(|e| HandlerBuilderToCodeError::RoutineHandler(e))?;
            rbs.push((name, rb));
        }
        for (name, rb) in rbs {
            self.b
                .join(rb)
                .map_err(|e| HandlerBuilderToCodeError::Join(name, e))?;
        }
        self.b
            .try_to_code()
            .map_err(|e| HandlerBuilderToCodeError::ToCode(e))
    }
}

impl<Builder, Label, Instr, PutInstr> MinInfStateNumTrait
    for HandlerBuilder<Builder, Label, Instr, PutInstr>
where
    Builder: MinInfStateNumTrait,
{
    fn state_num(&self) -> usize {
        self.b.state_num()
    }
    fn switch(&mut self, state_num: usize) -> usize {
        self.b.switch(state_num)
    }
}

pub type MISimpleHBuilder = HandlerBuilder<
    MinInfBuilder<String, MinInfBuildInstr<String>>,
    String,
    MinInfBuildInstr<String>,
    MinInfBuildInstr<String>,
>;
pub fn mi_simple_hbuilder_new(
    ma_return_bits: Option<usize>,
    tb_return_bits: Option<usize>,
) -> MISimpleHBuilder {
    MISimpleHBuilder::new(MinInfBuilder::new(), ma_return_bits, tb_return_bits)
}
pub fn mi_simple_hbuilder_new_1(return_bits: Option<usize>) -> MISimpleHBuilder {
    MISimpleHBuilder::new_1(MinInfBuilder::new(), return_bits)
}

pub type MIStdSVHBuilder =
    HandlerBuilder<MIStdSVBuilder, String, MinInfBInstrSingleSVInt<String>, MinInfBInstrSV<String>>;
pub fn mi_std_sv_hbuilder_new(
    ma_return_bits: Option<usize>,
    tb_return_bits: Option<usize>,
    state_num: usize,
) -> MIStdSVHBuilder {
    MIStdSVHBuilder::new(
        MIStdSVBuilder::new(MIStdSVRootBuilder::new(), state_num),
        ma_return_bits,
        tb_return_bits,
    )
}

pub fn mi_std_sv_hbuilder_new_1(return_bits: Option<usize>, state_num: usize) -> MIStdSVHBuilder {
    MIStdSVHBuilder::new_1(
        MIStdSVBuilder::new(MIStdSVRootBuilder::new(), state_num),
        return_bits,
    )
}
