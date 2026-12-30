//! TODO

mod reg_config;
mod settings;

use arbitrary_int::traits::Integer;
use lsm6dsv_registers::{
    AdvancedRegisterAddress::{FSM_LC_TIMEOUT_L, FSM_PROGRAMS, FSM_START_ADD_L},
    EmbFuncCfg, EmbFuncEnB, EmbFuncInt1, EmbFuncInt2,
    EmbeddedRegisterAddress::{
        EMB_FUNC_EN_A, EMB_FUNC_EN_B, EMB_FUNC_INT1, EMB_FUNC_INT2, FSM_ENABLE, FSM_INT1, FSM_INT2,
        FSM_ODR, PAGE_ADDRESS, PAGE_RW, PAGE_SEL, PAGE_VALUE,
    },
    FsmEnable, FsmInt1, FsmInt2, FuncCfgAccess, Md1Cfg, Md2Cfg, PageRw,
    RegisterAddress::{CTRL1, CTRL2, EMB_FUNC_CFG, FUNC_CFG_ACCESS, MD1_CFG, MD2_CFG},
};
use reg_config::*;
pub use settings::*;

/// Settings pertaining to this FSM (any configuration that doesn't affect the
/// instruction set available to the user is put in here).
#[derive(Debug, Default)]
pub struct Cluster<'a> {
    /// The data rate applied to all FSMs.
    pub data_rate: Odr,
    /// The maximum value of the long counter. Defaults to zero.
    pub long_counter: LongCounterRoute,
    /// The first FSM program and its routing.
    pub fsm_1: Option<FsmRoute<'a>>,
    /// The second FSM program and its routing.
    pub fsm_2: Option<FsmRoute<'a>>,
    /// The third FSM program and its routing.
    pub fsm_3: Option<FsmRoute<'a>>,
    /// The fourth FSM program and its routing.
    pub fsm_4: Option<FsmRoute<'a>>,
    /// The fifth FSM program and its routing.
    pub fsm_5: Option<FsmRoute<'a>>,
    /// The sixth FSM program and its routing.
    pub fsm_6: Option<FsmRoute<'a>>,
    /// The seventh FSM program and its routing.
    pub fsm_7: Option<FsmRoute<'a>>,
    /// The eighth FSM program and its routing.
    pub fsm_8: Option<FsmRoute<'a>>,
}

impl<'a> Cluster<'a> {
    fn routes(&self) -> [Option<FsmRoute<'a>>; 8] {
        [
            self.fsm_1, self.fsm_2, self.fsm_3, self.fsm_4, self.fsm_5, self.fsm_6, self.fsm_7,
            self.fsm_8,
        ]
    }

    /// Get the number of FSMs to be stored.\
    /// Note that this may be greater than the number of enabled FSMs as
    /// empty FSMs at lower indices than a used FSM will be written as empty
    /// FSMs but not enabled.
    fn max_fsm(&self) -> usize {
        self.routes()
            .into_iter()
            .enumerate()
            .filter_map(|(i, maybe_route)| maybe_route.map(|_| i + 1))
            .max()
            .expect("Tried to compile cluster with no FSMs!")
    }

    fn configs_prelude(&self) -> Vec<Configuration> {
        let lc_bytes = self.long_counter.timeout().as_u16().to_le_bytes();
        vec![
            // [0x01] := 0x00   // FUNC_CFG_ACCESS: disable access to embedded functions registers
            Configuration::write(FUNC_CFG_ACCESS.into(), 0x00),
            // [0x10] := 0x00   // CTRL1: turn off accelerometer
            Configuration::write(CTRL1.into(), 0x00),
            // [0x11] := 0x00   // CTRL2: turn off gyroscope
            Configuration::write(CTRL2.into(), 0x00),
            // [0x01] := 0x80   // FUNC_CFG_ACCESS (EMB_FUNC_REG_ACCESS): enable access to embedded functions registers
            Configuration::write(
                FUNC_CFG_ACCESS.into(),
                FuncCfgAccess::new()
                    .with_emb_func_reg_access(true)
                    .into_bits(),
            ),
            // [0x04] := 0x00   // EMB_FUNC_EN_A: disable embedded functions
            Configuration::write(EMB_FUNC_EN_A.into(), 0x00),
            // [0x05] := 0x00   // EMB_FUNC_EN_B: disable embedded functions, including FSM
            Configuration::write(EMB_FUNC_EN_B.into(), 0x00),
            // [0x17] := 0x40   // PAGE_RW (PAGE_WRITE): enable writings to embedded advanced features pages
            Configuration::write(
                PAGE_RW.into(),
                PageRw::new().with_page_write(true).into_bits(),
            ),
            // [0x02] := 0x11   // PAGE_SEL: select page 0x1 (FSM-related registers)
            Configuration::write(PAGE_SEL.into(), 0x11),
            // [0x08] := 0x7A   // PAGE_ADDRESS: select address 0x7A (FSM_LC_TIMEOUT_L register)
            #[allow(clippy::cast_enum_truncation)]
            Configuration::write(PAGE_ADDRESS.into(), FSM_LC_TIMEOUT_L as u8),
            // [0x09] := 0x..   // FSM_LC_TIMEOUT_L
            Configuration::write(PAGE_VALUE.into(), lc_bytes[0]),
            // [0x09] := 0x..   // FSM_LC_TIMEOUT_H
            Configuration::write(PAGE_VALUE.into(), lc_bytes[1]),
            // [0x08] := 0x7C   // PAGE_ADDRESS: select address 0x7C (FSM_PROGRAMS register)
            #[allow(clippy::cast_enum_truncation)]
            Configuration::write(PAGE_ADDRESS.into(), FSM_PROGRAMS as u8),
            // [0x09] := 0x01   // FSM_PROGRAMS
            Configuration::write(PAGE_VALUE.into(), self.max_fsm() as u8),
            // [0x08] := 0x7E   // PAGE_ADDRESS: select address 0x7E (FSM_START_ADD_L register)
            #[allow(clippy::cast_enum_truncation)]
            Configuration::write(PAGE_ADDRESS.into(), FSM_START_ADD_L as u8),
            // [0x09] := 0x00   // FSM_START_ADD_L
            Configuration::write(PAGE_VALUE.into(), 0x00),
            // [0x09] := 0x04   // FSM_START_ADD_H
            Configuration::write(PAGE_VALUE.into(), 0x04),
            // [0x02] := 0x41   // PAGE_SEL: select page 0x4 (FSM start address)
            Configuration::write(PAGE_SEL.into(), 0x41),
            // [0x08] := 0x00   // PAGE_ADDRESS: select address 0x00 (FSM start address)
            Configuration::write(PAGE_ADDRESS.into(), 0x00),
        ]
    }

    fn fsm_int1(&self) -> u8 {
        FsmInt1::new()
            .with_int1_fsm1(self.fsm_1.is_some_and(|r| r.int1()))
            .with_int1_fsm2(self.fsm_2.is_some_and(|r| r.int1()))
            .with_int1_fsm3(self.fsm_3.is_some_and(|r| r.int1()))
            .with_int1_fsm4(self.fsm_4.is_some_and(|r| r.int1()))
            .with_int1_fsm5(self.fsm_5.is_some_and(|r| r.int1()))
            .with_int1_fsm6(self.fsm_6.is_some_and(|r| r.int1()))
            .with_int1_fsm7(self.fsm_7.is_some_and(|r| r.int1()))
            .with_int1_fsm8(self.fsm_8.is_some_and(|r| r.int1()))
            .into_bits()
    }

    fn fsm_int2(&self) -> u8 {
        FsmInt2::new()
            .with_int2_fsm1(self.fsm_1.is_some_and(|r| r.int2()))
            .with_int2_fsm2(self.fsm_2.is_some_and(|r| r.int2()))
            .with_int2_fsm3(self.fsm_3.is_some_and(|r| r.int2()))
            .with_int2_fsm4(self.fsm_4.is_some_and(|r| r.int2()))
            .with_int2_fsm5(self.fsm_5.is_some_and(|r| r.int2()))
            .with_int2_fsm6(self.fsm_6.is_some_and(|r| r.int2()))
            .with_int2_fsm7(self.fsm_7.is_some_and(|r| r.int2()))
            .with_int2_fsm8(self.fsm_8.is_some_and(|r| r.int2()))
            .into_bits()
    }

    fn fsm_enable(&self) -> u8 {
        FsmEnable::new()
            .with_fsm1_en(self.fsm_1.is_some())
            .with_fsm2_en(self.fsm_2.is_some())
            .with_fsm3_en(self.fsm_3.is_some())
            .with_fsm4_en(self.fsm_4.is_some())
            .with_fsm5_en(self.fsm_5.is_some())
            .with_fsm6_en(self.fsm_6.is_some())
            .with_fsm7_en(self.fsm_7.is_some())
            .with_fsm8_en(self.fsm_8.is_some())
            .into_bits()
    }

    fn int1_long_counter(&self) -> u8 {
        EmbFuncInt1::new()
            .with_int1_fsm_lc(self.long_counter.int1())
            .into_bits()
    }

    fn int2_long_counter(&self) -> u8 {
        EmbFuncInt2::new()
            .with_int2_fsm_lc(self.long_counter.int2())
            .into_bits()
    }

    fn configs_epilogue(&self) -> Vec<Configuration> {
        vec![
            // [0x17] := 0x00   // PAGE_RW: disable writings to embedded advanced features pages, do not enable latched interrupt mode for embedded functions
            Configuration::write(PAGE_RW.into(), 0x00),
            // [0x5F] := 0x63   // FSM_ODR: set FSM ODR to ... Hz
            Configuration::write(FSM_ODR.into(), self.data_rate.into_bits()),
            // [0x46] := 0x82   // FSM_ENABLE (FSM2_EN, FSM8_EN): enable FSM2, FSM8
            Configuration::write(FSM_ENABLE.into(), self.fsm_enable()),
            // [0x0B] := 0x80   // FSM_INT1: do/don't route FSM programs on INT1 pin
            Configuration::write(FSM_INT1.into(), self.fsm_int1()),
            // [0x0F] := 0x00   // FSM_INT2: do/don't route FSM programs on INT2 pin
            Configuration::write(FSM_INT2.into(), self.fsm_int2()),
            // [0x0A] := 0x80   // EMB_FUNC_INT1: do/don't route FSM long counter on INT1 pin
            Configuration::write(EMB_FUNC_INT1.into(), self.int1_long_counter()),
            // [0x0E] := 0x00   // EMB_FUNC_INT2: do/don't route FSM long counter on INT2 pin
            Configuration::write(EMB_FUNC_INT2.into(), self.int2_long_counter()),
            // [0x04] := 0x00   // EMB_FUNC_EN_A: do not enable other embedded functions
            Configuration::write(EMB_FUNC_EN_A.into(), 0x00),
            // [0x05] := 0x01   // EMB_FUNC_EN_B (FSM_EN): enable FSM and no other embedded function
            Configuration::write(
                EMB_FUNC_EN_B.into(),
                EmbFuncEnB::new().with_fsm_en(true).into_bits(),
            ),
            // [0x01] := 0x00   // FUNC_CFG_ACCESS: disable access to embedded functions registers, do not enable control of the ASC registers by FSM
            Configuration::write(FUNC_CFG_ACCESS.into(), 0x00),
            // [0x5E] := 0x02   // MD1_CFG (INT1_EMB_FUNC): route embedded functions on INT1 pin
            Configuration::write(
                MD1_CFG.into(),
                Md1Cfg::new().with_int1_emb_func(true).into_bits(),
            ),
            // [0x5F] := 0x02   // MD2_CFG (INT2_EMB_FUNC): route embedded functions on INT2 pin
            Configuration::write(
                MD2_CFG.into(),
                Md2Cfg::new().with_int2_emb_func(true).into_bits(),
            ),
            // [0x63] := 0x10   // EMB_FUNC_CFG (EMB_FUNC_IRQ_MASK_XL_SETTL): enable masks for the execution trigger of the embedded functions
            Configuration::write(
                EMB_FUNC_CFG.into(),
                EmbFuncCfg::new()
                    .with_emb_func_irq_mask_xl_settl(true)
                    .into_bits(),
            ),
        ]
    }

    fn configs_empty_fsm() -> Vec<Configuration> {
        vec![
            // [0x09] := 0x00   // FSM1 (0x00): CONFIG_A
            Configuration::write(PAGE_VALUE.into(), 0x00),
            // [0x09] := 0x00   // FSM1 (0x01): CONFIG_B
            Configuration::write(PAGE_VALUE.into(), 0x00),
            // [0x09] := 0x06   // FSM1 (0x02): SIZE
            Configuration::write(PAGE_VALUE.into(), 0x06),
            // [0x09] := 0x00   // FSM1 (0x03): SETTINGS
            Configuration::write(PAGE_VALUE.into(), 0x00),
            // [0x09] := 0x00   // FSM1 (0x04): RESET_POINTER
            Configuration::write(PAGE_VALUE.into(), 0x00),
            // [0x09] := 0x00   // FSM1 (0x05): PROGRAM_POINTER
            Configuration::write(PAGE_VALUE.into(), 0x00),
        ]
    }

    /// Export the current cluster of FSMs to JSON to be read by
    /// the `st-mems-reg-config-conv` crate for writing.
    pub fn export_to_json(&self) -> Result<String, serde_json::Error> {
        let configuration: Vec<Configuration> = self
            .configs_prelude()
            .into_iter()
            .chain(
                self.routes()
                    .into_iter()
                    .take(self.max_fsm())
                    .flat_map(|x| match x {
                        Some(route) => route.program().configs(),
                        None => Self::configs_empty_fsm(),
                    }),
            )
            .chain(self.configs_epilogue())
            .collect();
        let out = Root {
            sensors: vec![Sensor {
                configuration,
                outputs: self
                    .routes()
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, maybe_route)| maybe_route.map(|_| Output::from_fsm(i + 1)))
                    .collect(),
                ..Default::default()
            }],
            ..Default::default()
        };
        serde_json::to_string_pretty(&out)
    }
}
