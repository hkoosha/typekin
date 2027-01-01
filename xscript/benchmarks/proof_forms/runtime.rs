// What a stepped domain costs at runtime, for `xscript/snippets/asm_probe.py`.

#[typekin::integral(domain = mul(2) | mul(3))]
pub struct Either(u32);
#[typekin::integral(domain = mul(6))]
pub struct Six(u32);
#[typekin::integral(domain = mul(2) | mul(3), friend = Within for Six)]
pub struct FromSix(u32);

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_check(value: u32) -> bool {
    return value % 2 == 0 || value % 3 == 0;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_check(value: u32) -> bool {
    return Either::try_make(value).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_within(value: u32) -> u32 {
    return value;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_within(value: Six) -> FromSix {
    return FromSix::of(value);
}
