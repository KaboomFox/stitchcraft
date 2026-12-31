//! The VectorCraft plug-in ABI v1 shim (wasm32 only).
//!
//! VectorCraft calls these exports with offsets into the module's linear memory. Turning those offsets
//! into slices needs `unsafe`; this module is the single place in StitchCraft where that is allowed
//! (`cargo xtask unsafe-audit` checks it). It only moves bytes: all logic lives in safe, natively tested
//! code (`crate::effect`, `crate::manifest`).
//!
//! Contract (VectorCraft `docs/plugins.md`): no imports; `vc_abi_version() -> 1`; `vc_manifest()` and
//! `vc_run()` return `(len << 32) | ptr` of UTF-8 JSON, or a negative code; `vc_alloc` blocks are never
//! freed because every run gets a fresh instance.
//!
//! **Memory.** For the same reason the StitchCraft Letters module frees nothing else either (`crate::memory`): VectorCraft counts its instructions, and
//! keeping lists of free blocks took half of those a name has.
#![allow(unsafe_code)]

/// The allocator of the StitchCraft Letters module.
#[cfg(all(target_arch = "wasm32", feature = "letters"))]
struct Memory(crate::memory::OneRun);

// SAFETY: a module for wasm32-unknown-unknown has one thread.
#[cfg(all(target_arch = "wasm32", feature = "letters"))]
unsafe impl Sync for Memory {}

#[cfg(all(target_arch = "wasm32", feature = "letters"))]
#[global_allocator]
static MEMORY: Memory = Memory(crate::memory::OneRun::new());

/// The address that `pages` more pages of the module's memory start at.
#[cfg(all(target_arch = "wasm32", feature = "letters"))]
fn grow(pages: usize) -> Option<usize> {
    let before = core::arch::wasm32::memory_grow::<0>(pages);
    // The host answers with -1 when it gives none.
    (before != usize::MAX).then_some(before).and_then(|before| before.checked_mul(crate::memory::PAGE))
}

// SAFETY: a block lies in memory that `memory_grow` gave, starts at a multiple of its alignment, and no other block lies on it until it is given
// back (`crate::memory`). Nothing here allocates or panics.
#[cfg(all(target_arch = "wasm32", feature = "letters"))]
unsafe impl std::alloc::GlobalAlloc for Memory {
    /// # Safety
    ///
    /// As [`std::alloc::GlobalAlloc::alloc`].
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        self.0.take(layout.size(), layout.align(), grow).map_or(std::ptr::null_mut(), |block| block as *mut u8)
    }

    /// # Safety
    ///
    /// As [`std::alloc::GlobalAlloc::dealloc`].
    unsafe fn dealloc(&self, block: *mut u8, layout: std::alloc::Layout) {
        self.0.give_back(block as usize, layout.size());
    }

    /// # Safety
    ///
    /// As [`std::alloc::GlobalAlloc::realloc`].
    unsafe fn realloc(&self, block: *mut u8, layout: std::alloc::Layout, size: usize) -> *mut u8 {
        if self.0.resize(block as usize, layout.size(), size) {
            return block;
        }
        let new = self.0.take(size, layout.align(), grow).map_or(std::ptr::null_mut(), |block| block as *mut u8);
        if !new.is_null() {
            // SAFETY: a block that can't be resized grows, so both blocks hold the old one's bytes, and they don't overlap.
            unsafe { std::ptr::copy_nonoverlapping(block, new, layout.size()) };
        }
        new
    }
}

/// The plug-in ABI version this module implements.
#[unsafe(no_mangle)]
pub extern "C" fn vc_abi_version() -> u32 {
    1
}

/// `(len << 32) | ptr` of the manifest JSON.
#[unsafe(no_mangle)]
pub extern "C" fn vc_manifest() -> u64 {
    match serde_json::to_vec(&crate::MODULE.manifest()) {
        Ok(bytes) => pack(bytes.leak()),
        Err(_) => 0,
    }
}

/// A block of `size` bytes the host may write into, or 0 if it cannot be allocated.
#[unsafe(no_mangle)]
pub extern "C" fn vc_alloc(size: u32) -> u32 {
    let Ok(size) = usize::try_from(size) else { return 0 };
    let mut block = Vec::<u8>::new();
    if block.try_reserve_exact(size).is_err() {
        return 0;
    }
    let ptr = block.as_mut_ptr();
    std::mem::forget(block);
    // On wasm32 a pointer is 32 bits wide, so the conversion is exact.
    u32::try_from(ptr as usize).unwrap_or(0)
}

/// Runs the plug-in on `input` (the objects JSON) with `params` (the validated parameters JSON).
///
/// # Safety
///
/// The host guarantees that both blocks came from [`vc_alloc`] and hold `input_len` and `params_len`
/// initialized bytes (ABI v1).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vc_run(input: *const u8, input_len: u32, params: *const u8, params_len: u32) -> i64 {
    let (Ok(input_len), Ok(params_len)) = (usize::try_from(input_len), usize::try_from(params_len)) else {
        return crate::effect::RunError::BadInput.code();
    };
    // SAFETY: per this function's contract, `input` points to `input_len` initialized bytes from `vc_alloc`.
    let input = unsafe { std::slice::from_raw_parts(input, input_len) };
    // SAFETY: per this function's contract, `params` points to `params_len` initialized bytes from `vc_alloc`.
    let params = unsafe { std::slice::from_raw_parts(params, params_len) };
    match crate::MODULE.run(input, params) {
        Ok(bytes) => i64::try_from(pack(bytes.leak())).unwrap_or(crate::effect::RunError::Encode.code()),
        Err(e) => e.code(),
    }
}

/// `(len << 32) | ptr` for bytes that stay alive for the rest of this instance.
fn pack(bytes: &'static [u8]) -> u64 {
    let len = u64::try_from(bytes.len()).unwrap_or(0);
    let ptr = u64::try_from(bytes.as_ptr() as usize).unwrap_or(0);
    halves(len, ptr)
}

/// `len` in the high 32 bits and `ptr` in the low 32 bits, where a wasm32 pointer fits.
fn halves(len: u64, ptr: u64) -> u64 {
    (len << 32) | ptr
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Natively a pointer is wider than 32 bits, so a packed reply cannot be taken apart here; the contract
    /// tests read the manifest through the shim in VectorCraft's host. Here the reply is not a failure's.
    #[test]
    fn the_shim_speaks_abi_v1_and_serves_a_manifest() {
        assert_eq!(vc_abi_version(), 1);
        assert!(vc_manifest() > 1);
    }

    #[test]
    fn a_reply_is_its_length_above_its_address() {
        assert_eq!(halves(3, 0x0001_2340), 0x0000_0003_0001_2340);
        assert_eq!(halves(0x00AB_CDEF, 0xFFFF_FFF0), 0x00AB_CDEF_FFFF_FFF0);
        assert_eq!(halves(0, 0x10), 0x10);
    }

    /// A block of no bytes is no failure, and a block the host is given holds the bytes it asked for.
    /// Natively a pointer is wider than 32 bits, so a block is usually refused with 0 here.
    #[test]
    fn a_block_given_holds_the_bytes_asked_for() {
        assert_ne!(vc_alloc(0), 0, "0 means the block could not be allocated");
        let block = vc_alloc(64);
        if block != 0 {
            let at = block as usize as *mut u8;
            // SAFETY: a block `vc_alloc` gives is a live allocation of 64 bytes that nothing else uses.
            let bytes = unsafe { std::slice::from_raw_parts_mut(at, 64) };
            bytes.fill(7);
            assert!(bytes.iter().all(|byte| *byte == 7));
        }
    }
}
