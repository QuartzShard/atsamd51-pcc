#![no_std]
use core::marker::PhantomData;

#[cfg(feature="adafruit-branch")]
use atsamd_hal_git as atsamd_hal;

use atsamd_hal::{
	clock::v2::{apb::ApbClk, types as token},
	dmac,
	gpio::{AlternateK, PA12, PA13, PA14, PA16, PA17, PA18, PA19, PA20, PA21, PA22, PA23, Pin},
	pac,
};



mutually_exclusive_features::exactly_one_of!(
    "samd51g",
    "samd51j",
    "samd51n",
    "samd51p",
    "same51g",
    "same51j",
    "same51n",
    "adafruit-branch"
);


// Marks valid Ptr sizes
pub trait ReadSize: seal::Sealed {
	type PtrSize: dmac::Beat;
	fn configure(pcc: &pac::Pcc);
}

// Marker traits for capture modes.
// TODO: Refactor to separate DSIZE and ISIZE params, to allow scaling config, etc.
pub struct EightBit1data {}
impl seal::Sealed for EightBit1data {}
impl ReadSize for EightBit1data {
	type PtrSize = u8;

	fn configure(pcc: &pac::Pcc) {
		pcc.mr().modify(|_, w| {
			w // Settings
				.isize()
				._8bits()
				// No rescaling needed for 8-bit
				.scale()
				.clear_bit()
				.dsize()
				._1data()
				// Don't ignore V/HSync and always sample
				.alwys()
				.clear_bit()
				// Sample every time
				.halfs()
				.clear_bit()
		});
	}
}
pub struct TenBit1data {}
impl seal::Sealed for TenBit1data {}
impl ReadSize for TenBit1data {
	type PtrSize = u16;

	fn configure(pcc: &pac::Pcc) {
		pcc.mr().modify(|_, w| {
			w // Settings
				.isize()
				._10bits()
				.scale()
				.set_bit()
				.dsize()
				._1data()
				// Don't ignore V/HSync and always sample
				.alwys()
				.clear_bit()
				// Sample every time
				.halfs()
				.clear_bit()
		});
	}
}
pub struct EightBit2data {}
impl seal::Sealed for EightBit2data {}
impl ReadSize for EightBit2data {
	type PtrSize = u16;

	fn configure(pcc: &pac::Pcc) {
		pcc.mr().modify(|_, w| {
			w // Settings
				.isize()
				._8bits()
				// No rescaling needed for 8-bit
				.scale()
				.clear_bit()
				.dsize()
				._2data()
				// Don't ignore V/HSync and always sample
				.alwys()
				.clear_bit()
				// Sample every time
				.halfs()
				.clear_bit()
		});
	}
}
pub struct TenBit2data {}
impl seal::Sealed for TenBit2data {}
impl ReadSize for TenBit2data {
	type PtrSize = u32;

	fn configure(pcc: &pac::Pcc) {
		pcc.mr().modify(|_, w| {
			w // Settings
				.isize()
				._10bits()
				.scale()
				.set_bit()
				.dsize()
				._2data()
				// Don't ignore V/HSync and always sample
				.alwys()
				.clear_bit()
				// Sample every time
				.halfs()
				.clear_bit()
		});
	}
}
pub struct EightBit4data {}
impl seal::Sealed for EightBit4data {}
impl ReadSize for EightBit4data {
	type PtrSize = u32;

	fn configure(pcc: &pac::Pcc) {
		pcc.mr().modify(|_, w| {
			w // Settings
				.isize()
				._8bits()
				// No rescaling needed for 8-bit
				.scale()
				.clear_bit()
				.dsize()
				._4data()
				// Don't ignore V/HSync and always sample
				.alwys()
				.clear_bit()
				// Sample every time
				.halfs()
				.clear_bit()
		});
	}
}

pub struct SyncPins {
	pub den1: PccPin<PA12>,
	pub den2: PccPin<PA13>,
}
pub trait ReadablePin {
	fn is_high(&self) -> bool;
	fn is_low(&self) -> bool;
}

impl<I> ReadablePin for Pin<I, AlternateK>
where
	I: atsamd_hal::gpio::PinId,
{
    #[inline]
	fn is_high(&self) -> bool {
		let port = unsafe { &(*pac::Port::steal()) };
		let group = I::DYN.group as usize;
		let pin = I::DYN.num;
		(port.group(group).in_().read().bits() & (1 << pin)) != 0
	}
    
    #[inline]
	fn is_low(&self) -> bool {
		!self.is_high()
	}
}
type PccPin<P> = Pin<P, AlternateK>;
pub struct Pcc<R: ReadSize> {
	pcc:        pac::Pcc,
	_apb_token: ApbClk<token::Pcc>,

	// Pins are managed by hardware, so they're "unused" in the code. 
    // We still want to own them though
	// Clock & Sync
	sync:      Option<SyncPins>,
	_clk:      PccPin<PA14>,
	// Byte capture
	_dpin_0:   PccPin<PA16>,
	_dpin_1:   PccPin<PA17>,
	_dpin_2:   PccPin<PA18>,
	_dpin_3:   PccPin<PA19>,
	_dpin_4:   PccPin<PA20>,
	_dpin_5:   PccPin<PA21>,
	_dpin_6:   PccPin<PA22>,
	_dpin_7:   PccPin<PA23>,
	// 10 bit mode
	//_dpin_8: PccPin<PB14>,
	//_dpin_9: PccPin<PB15>,
	_readsize: PhantomData<R>,
}

impl<R: ReadSize> Pcc<R> {
	pub fn new(
		pcc: pac::Pcc,
		pa12: PccPin<PA12>,
		pa13: PccPin<PA13>,
		pa14: PccPin<PA14>,
		pa16: PccPin<PA16>,
		pa17: PccPin<PA17>,
		pa18: PccPin<PA18>,
		pa19: PccPin<PA19>,
		pa20: PccPin<PA20>,
		pa21: PccPin<PA21>,
		pa22: PccPin<PA22>,
		pa23: PccPin<PA23>,
		//pb14: PccPin<PB14>,
		//pb15: PccPin<PB15>,
		pcc_clk: ApbClk<token::Pcc>,
	) -> Self {
		// Configure PCC for 8-bit RGB888 mode. Reset at this point
		pcc.idr().write(|w| {
			w // Interrupt masks
				.drdy()
				.set_bit()
				.ovre()
				.set_bit()
		});

		R::configure(&pcc);

		// Enable the peripheral
		pcc.mr().modify(|_, w| w.pcen().set_bit());

		Self {
			pcc,
			_apb_token: pcc_clk,
			sync: Some(SyncPins {
				den1: pa12,
				den2: pa13,
			}),
			_clk: pa14,
			_dpin_0: pa16,
			_dpin_1: pa17,
			_dpin_2: pa18,
			_dpin_3: pa19,
			_dpin_4: pa20,
			_dpin_5: pa21,
			_dpin_6: pa22,
			_dpin_7: pa23,
			//_dpin_8: pb14,
			//_dpin_9: pb15,
			_readsize: PhantomData,
		}
	}

	/// Exposes the pac object for register access. Behave yourself, don't enable it
    /// WARNING: using pcc.reg().write() will reset the entire register! You probably want
    /// pcc.reg().modify()
	pub fn configure<F>(&self, f: F)
	where
		F: FnOnce(&pac::Pcc),
	{
		self.pcc.mr().modify(|_, w| w.pcen().clear_bit());
		f(&self.pcc);
		self.pcc.mr().modify(|_, w| w.pcen().set_bit());
	}

	/// Wait for DRDY and return the RDATA Register. Interpretation is conf dependant
	/// 8bit, DSIZE = 4, SCALE = 0 -> raw: u32 = [byte3, byte2, byte1, byte0]
	pub fn read_blocking(&self) -> u32 {
		loop {
			if let Some(raw) = self.read_nb() {
				break raw;
			}
		}
	}

	/// Poll DRDY, return Some(raw) if ready
	pub fn read_nb(&self) -> Option<u32> {
		if self.pcc.isr().read().drdy().bit() {
			Some(self.pcc.rhr().read().rdata().bits())
		} else {
			None
		}
	}

	pub fn read_flags(&self) -> pac::generic::R<pac::pcc::isr::IsrSpec> {
		self.pcc.isr().read()
	}

	pub fn take_sync_pins(&mut self) -> Option<SyncPins> {
		self.sync.take()
	}

	pub fn return_sync_pins(&mut self, sync: SyncPins) {
		self.sync.replace(sync);
	}
}

// Allow a PCC to be used as a DMAC source. 
// TODO: Refactor this to the PCC owns the transfer, not the other way around.
unsafe impl<R: ReadSize> dmac::Buffer for Pcc<R> {
	type Beat = R::PtrSize;

	fn dma_ptr(&mut self) -> *mut Self::Beat {
		self.pcc.rhr().as_ptr() as *mut Self::Beat
	}

	fn incrementing(&self) -> bool {
		false
	}

	fn buffer_len(&self) -> usize {
		1
    }
}

mod seal {
	pub trait Sealed {}
}
