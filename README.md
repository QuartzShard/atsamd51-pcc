# atsamd-pcc

This is a driver for the Parallel Capture Controller on the SAMD/E5x series for chips - specifically the `same51j` (because that's what I have on hand).  It's probably better used as reference than directly in its current state, but I have sucessfully used this in conjunction with DMA to read from a DVP camera like so:
```rust
#[repr(C)]
pub struct Pixel {
	pub r: u8,
	pub g: u8,
	pub b: u8,
}
pub type Frame = [[Pixel; H_RES]; V_RES];
pub type FrameBuf = [u32; H_RES * V_RES * 3 / 4];
pub fn read_frame(&mut self) -> Result<&Frame, i2c::Error> {
    // Prime transfer
    let xfer = self
        .pcc_xfer_handle
        .take()
        .expect("TRANSFER DROPPED")
        .begin(TriggerSource::PccRx, dmac::TriggerAction::Burst);
    
    // -- Prompt camera to capture a frame here --

    // Wait for full buffer read
    let (channel, pcc, framebuffer) = xfer.wait();
    if pcc.read_flags().ovre().bit_is_set() {
        log::error!("PCC Overrun!")
    }

    self.pcc_xfer_handle.replace(
        Transfer::new(channel, pcc, framebuffer, false).expect("DMA Transfer INIT FAIL"),
    );

    #[allow(static_mut_refs)]
    let frame: Frame = unsafe { 
        // PCC packs reads in [B3, B2, B1, B0] order, reversing the bits will make the in-memory odering of the data the same as the "finished" frame.
        for read in &mut FRAMEBUFFER {
            *read = read.to_be();
        }
        core::mem::transmute(&FRAMEBUFFER) 
    };
    Ok(frame)
}
```
