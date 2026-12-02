#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
pub struct MsLlHookStruct {
    pub pt: Point,
    pub mouse_data: u32,
    pub flags: u32,
    pub time: u32,
    pub dw_extra_info: usize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct KeyboardInput {
    pub virtual_key: u16,
    pub scan_code: u16,
    pub flags: u32,
    pub time: u32,
    pub extra_info: usize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct MouseInput {
    pub dx: i32,
    pub dy: i32,
    pub mouse_data: u32,
    pub flags: u32,
    pub time: u32,
    pub extra_info: usize,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct HardwareInput {
    pub message: u32,
    pub param_low: u16,
    pub param_high: u16,
}

#[repr(C)]
pub union InputData {
    pub keyboard: KeyboardInput,
    pub mouse: MouseInput,
    pub hardware: HardwareInput,
}

#[repr(C)]
pub struct Input {
    pub input_type: u32,
    pub data: InputData,
}
