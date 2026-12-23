//! [`TmdsScdc`] for culvert-async's SCDC client (the `culvert-async` feature).
//!
//! [`TmdsScdc`] is implemented for `culvert_async::Scdc<T>` itself and for a mutable borrow
//! of it, over any async `ScdcTransport`; the twin, [`SendTmdsScdc`], for culvert-async's
//! `SendScdc<T>` and a borrow of it, over a `SendScdcTransport`. Errors are culvert's,
//! wrapped in spiritlevel's [`CulvertError`] so that they carry a
//! [`DdcErrorKind`](crate::DdcErrorKind), the same type spiritlevel's sync adapter returns.

use culvert_async::{
    ClearableUpdateFlags, FfeLevels, FrlConfig, FrlRate, ReadModifyWriteError, Scdc, ScdcTransport,
    SendScdc, SendScdcTransport, TmdsConfig,
};

use crate::{
    CulvertError, ScramblingStatus, SendTmdsScdc, SinkTmdsConfig, TmdsConfigReading, TmdsScdc,
    UpdateError,
};

fn config(config: SinkTmdsConfig) -> TmdsConfig {
    TmdsConfig {
        scrambling_enable: config.scrambling_enable,
        high_tmds_clock_ratio: config.high_tmds_clock_ratio,
    }
}

fn update_error<E>(error: ReadModifyWriteError<E>) -> UpdateError<CulvertError<E>> {
    match error {
        ReadModifyWriteError::Read(e) => UpdateError::Read(CulvertError(e)),
        ReadModifyWriteError::Write(e) => UpdateError::Write(CulvertError(e)),
    }
}

/// culvert-async's client, as spiritlevel's culvert adapter implements the sync trait for
/// culvert's: `update_tmds_config` is the client's read-modify-write, and the bytes read
/// reach [`TmdsConfigReading::raw`] and [`ScramblingStatus::raw`].
///
/// The plain trait, not the twin: implementing both for one type would conflict with the
/// blanket implementation. Its futures are `Send` all the same where the compiler can see
/// the transport: in code generic over `T: SendScdcTransport` that names `Scdc<T>`, the
/// driver's futures are `Send` under the conditions the crate root gives ("`Send`
/// futures").
///
/// The client has inherent methods named like five of these (`read_tmds_config`,
/// `write_tmds_config`, `update_tmds_config`, `read_sink_version`, `write_source_version`),
/// with culvert's types, and a method call picks those over the trait's: with `TmdsScdc` in
/// scope, `scdc.read_tmds_config()` still returns culvert's reading. Call the trait's
/// through the trait, `TmdsScdc::read_tmds_config(&mut scdc)`, as the driver does.
impl<T: ScdcTransport> TmdsScdc for Scdc<T> {
    type Error = CulvertError<T::Error>;

    async fn write_tmds_config(&mut self, sink: SinkTmdsConfig) -> Result<(), Self::Error> {
        Ok(Scdc::write_tmds_config(self, config(sink)).await?)
    }

    async fn update_tmds_config(
        &mut self,
        sink: SinkTmdsConfig,
    ) -> Result<(), UpdateError<Self::Error>> {
        Scdc::update_tmds_config(self, config(sink))
            .await
            .map_err(update_error)
    }

    async fn read_tmds_config(&mut self) -> Result<TmdsConfigReading, Self::Error> {
        let reading = Scdc::read_tmds_config(self).await?;
        Ok(TmdsConfigReading::new(
            SinkTmdsConfig::new(
                reading.config.scrambling_enable,
                reading.config.high_tmds_clock_ratio,
            ),
            reading.raw,
        ))
    }

    async fn read_scrambling_status(&mut self) -> Result<ScramblingStatus, Self::Error> {
        let status = self.read_scrambler_status().await?;
        Ok(ScramblingStatus::new(status.scrambling_active, status.raw))
    }

    async fn read_sink_version(&mut self) -> Result<u8, Self::Error> {
        Ok(Scdc::read_sink_version(self).await?)
    }

    async fn write_source_version(&mut self, version: u8) -> Result<(), Self::Error> {
        Ok(Scdc::write_source_version(self, version).await?)
    }

    async fn clear_frl_rate(&mut self) -> Result<(), Self::Error> {
        // `Config_1` as 0: no FRL rate, FFE levels 0.
        Ok(self
            .write_frl_config(FrlConfig::new(FrlRate::NotSupported, FfeLevels::default()))
            .await?)
    }

    async fn clear_flt_update(&mut self) -> Result<bool, UpdateError<Self::Error>> {
        let flags = self
            .read_update_flags()
            .await
            .map_err(|e| UpdateError::Read(CulvertError(e)))?;
        if flags.flt_update {
            let only_flt_update =
                ClearableUpdateFlags::new(false, false, false, false, true, false);
            self.clear_update_flags(only_flt_update)
                .await
                .map_err(|e| UpdateError::Write(CulvertError(e)))?;
        }
        Ok(flags.flt_update)
    }
}

/// The client lent to the driver, so one client serves the SCDC setup, FRL training, TMDS
/// bring-up and health reads in turn without being moved. Its futures are `Send` under the
/// same conditions as the client's.
impl<T: ScdcTransport> TmdsScdc for &mut Scdc<T> {
    type Error = CulvertError<T::Error>;

    async fn write_tmds_config(&mut self, sink: SinkTmdsConfig) -> Result<(), Self::Error> {
        TmdsScdc::write_tmds_config(&mut **self, sink).await
    }

    async fn update_tmds_config(
        &mut self,
        sink: SinkTmdsConfig,
    ) -> Result<(), UpdateError<Self::Error>> {
        TmdsScdc::update_tmds_config(&mut **self, sink).await
    }

    async fn read_tmds_config(&mut self) -> Result<TmdsConfigReading, Self::Error> {
        TmdsScdc::read_tmds_config(&mut **self).await
    }

    async fn read_scrambling_status(&mut self) -> Result<ScramblingStatus, Self::Error> {
        TmdsScdc::read_scrambling_status(&mut **self).await
    }

    async fn read_sink_version(&mut self) -> Result<u8, Self::Error> {
        TmdsScdc::read_sink_version(&mut **self).await
    }

    async fn write_source_version(&mut self, version: u8) -> Result<(), Self::Error> {
        TmdsScdc::write_source_version(&mut **self, version).await
    }

    async fn clear_frl_rate(&mut self) -> Result<(), Self::Error> {
        TmdsScdc::clear_frl_rate(&mut **self).await
    }

    async fn clear_flt_update(&mut self) -> Result<bool, UpdateError<Self::Error>> {
        TmdsScdc::clear_flt_update(&mut **self).await
    }
}

/// culvert-async's client for code bounded by [`SendTmdsScdc`], which takes no `Scdc<T>`.
/// With culvert-async's `plumbob-async` feature, which this crate does not enable,
/// `SendScdc<T>` is also plumbob-async's `SendScdcClient`, so one client serves FRL training
/// and TMDS bring-up there. Each method is `Scdc<T>`'s [`TmdsScdc`] one.
impl<T: SendScdcTransport> SendTmdsScdc for SendScdc<T> {
    type Error = CulvertError<T::Error>;

    async fn write_tmds_config(&mut self, sink: SinkTmdsConfig) -> Result<(), Self::Error> {
        TmdsScdc::write_tmds_config(self.scdc_mut(), sink).await
    }

    async fn update_tmds_config(
        &mut self,
        sink: SinkTmdsConfig,
    ) -> Result<(), UpdateError<Self::Error>> {
        TmdsScdc::update_tmds_config(self.scdc_mut(), sink).await
    }

    async fn read_tmds_config(&mut self) -> Result<TmdsConfigReading, Self::Error> {
        TmdsScdc::read_tmds_config(self.scdc_mut()).await
    }

    async fn read_scrambling_status(&mut self) -> Result<ScramblingStatus, Self::Error> {
        TmdsScdc::read_scrambling_status(self.scdc_mut()).await
    }

    async fn read_sink_version(&mut self) -> Result<u8, Self::Error> {
        TmdsScdc::read_sink_version(self.scdc_mut()).await
    }

    async fn write_source_version(&mut self, version: u8) -> Result<(), Self::Error> {
        TmdsScdc::write_source_version(self.scdc_mut(), version).await
    }

    async fn clear_frl_rate(&mut self) -> Result<(), Self::Error> {
        TmdsScdc::clear_frl_rate(self.scdc_mut()).await
    }

    async fn clear_flt_update(&mut self) -> Result<bool, UpdateError<Self::Error>> {
        TmdsScdc::clear_flt_update(self.scdc_mut()).await
    }
}

/// The `Send` client lent to the driver, as `&mut Scdc<T>` lends the plain one.
impl<T: SendScdcTransport> SendTmdsScdc for &mut SendScdc<T> {
    type Error = CulvertError<T::Error>;

    async fn write_tmds_config(&mut self, sink: SinkTmdsConfig) -> Result<(), Self::Error> {
        SendTmdsScdc::write_tmds_config(&mut **self, sink).await
    }

    async fn update_tmds_config(
        &mut self,
        sink: SinkTmdsConfig,
    ) -> Result<(), UpdateError<Self::Error>> {
        SendTmdsScdc::update_tmds_config(&mut **self, sink).await
    }

    async fn read_tmds_config(&mut self) -> Result<TmdsConfigReading, Self::Error> {
        SendTmdsScdc::read_tmds_config(&mut **self).await
    }

    async fn read_scrambling_status(&mut self) -> Result<ScramblingStatus, Self::Error> {
        SendTmdsScdc::read_scrambling_status(&mut **self).await
    }

    async fn read_sink_version(&mut self) -> Result<u8, Self::Error> {
        SendTmdsScdc::read_sink_version(&mut **self).await
    }

    async fn write_source_version(&mut self, version: u8) -> Result<(), Self::Error> {
        SendTmdsScdc::write_source_version(&mut **self, version).await
    }

    async fn clear_frl_rate(&mut self) -> Result<(), Self::Error> {
        SendTmdsScdc::clear_frl_rate(&mut **self).await
    }

    async fn clear_flt_update(&mut self) -> Result<bool, UpdateError<Self::Error>> {
        SendTmdsScdc::clear_flt_update(&mut **self).await
    }
}

#[cfg(test)]
mod tests {
    use core::future::Future;
    use core::pin::pin;
    use core::sync::atomic::{AtomicU32, Ordering};
    use core::task::{Context, Poll, Waker};

    use culvert_async::{ScdcError, SendScdcTransport};

    use super::*;
    use culvert::codec::{
        self, CONFIG_1, SCRAMBLER_STATUS, SINK_VERSION, SOURCE_VERSION, TMDS_CONFIG, UPDATE_0,
    };

    use crate::{DdcError, DdcErrorKind, NoAcknowledgeSource};

    // The register addresses and bit layouts below are culvert's register map
    // (`culvert::codec`), which the client encodes and decodes with.

    /// `Update_0` with only `FLT_update` set.
    fn flt_update() -> u8 {
        codec::encode_clear_update_flags(ClearableUpdateFlags::new(
            false, false, false, false, true, false,
        ))
    }

    /// `Update_0` with two other flags set, `Status_Update` and `CED_Update`.
    fn other_flags() -> u8 {
        codec::encode_clear_update_flags(ClearableUpdateFlags::new(
            true, true, false, false, false, false,
        ))
    }

    /// A `TMDS_Config` byte with bits set outside the two the trait writes.
    const TMDS_CONFIG_OTHER_BITS: u8 = 0xF0;

    /// Polls a future whose I/O completes at once.
    fn ready<F: Future>(future: F) -> F::Output {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => unreachable!("the register file never waits"),
        }
    }

    const NACK: DdcErrorKind = DdcErrorKind::NoAcknowledge(NoAcknowledgeSource::Address);

    /// An async transport over a register file, failing every transfer from `fail_from` on
    /// with a NACK. `Update_0` is write-1-to-clear, as culvert's register map has it
    /// (`clear_update_flags`). Implemented as the twin, so
    /// it is `Sync` as a `Send` caller's transport is, and serves the plain implementations
    /// through hdmi-hal-async's blanket implementation.
    struct Sink {
        regs: [u8; 0x40],
        transfers: AtomicU32,
        fail_from: u32,
        /// Every `Source_Version` written, the latest in the low byte.
        source_versions: u32,
    }

    impl Sink {
        fn new() -> Self {
            Self {
                regs: [0; 0x40],
                transfers: AtomicU32::new(0),
                fail_from: u32::MAX,
                source_versions: 0,
            }
        }

        fn transfer(&self) -> Result<(), DdcErrorKind> {
            if self.transfers.fetch_add(1, Ordering::Relaxed) >= self.fail_from {
                Err(NACK)
            } else {
                Ok(())
            }
        }
    }

    impl SendScdcTransport for Sink {
        type Error = DdcErrorKind;

        async fn read(&self, reg: u8) -> Result<u8, DdcErrorKind> {
            self.transfer().map(|()| self.regs[usize::from(reg)])
        }

        async fn write(&mut self, reg: u8, value: u8) -> Result<(), DdcErrorKind> {
            self.transfer()?;
            if reg == SOURCE_VERSION {
                self.source_versions = (self.source_versions << 8) | u32::from(value);
            }
            if reg == UPDATE_0 {
                self.regs[usize::from(UPDATE_0)] &= !value;
            } else {
                self.regs[usize::from(reg)] = value;
            }
            Ok(())
        }

        async fn read_block(&self, reg: u8, buf: &mut [u8]) -> Result<(), DdcErrorKind> {
            self.transfer()?;
            let start = usize::from(reg);
            buf.copy_from_slice(&self.regs[start..start + buf.len()]);
            Ok(())
        }
    }

    /// A sink with each register the trait touches set to a value that tells it apart.
    fn sink() -> Sink {
        let mut sink = Sink::new();
        sink.regs[usize::from(SINK_VERSION)] = 1;
        sink.regs[usize::from(UPDATE_0)] = flt_update() | other_flags();
        sink.regs[usize::from(TMDS_CONFIG)] = TMDS_CONFIG_OTHER_BITS;
        sink.regs[usize::from(SCRAMBLER_STATUS)] = 0x81;
        sink.regs[usize::from(CONFIG_1)] = 0x53;
        sink
    }

    /// Every method through `scdc`, with what each returns.
    fn exercise<S: TmdsScdc<Error = CulvertError<DdcErrorKind>>>(scdc: &mut S) {
        assert_eq!(ready(scdc.read_sink_version()).unwrap(), 1);
        ready(scdc.write_source_version(2)).unwrap();
        ready(scdc.write_source_version(3)).unwrap();
        ready(scdc.clear_frl_rate()).unwrap();
        assert!(
            ready(scdc.clear_flt_update()).unwrap(),
            "FLT_update was set"
        );
        assert!(!ready(scdc.clear_flt_update()).unwrap(), "and is now clear");

        let both = TmdsConfig {
            scrambling_enable: true,
            high_tmds_clock_ratio: true,
        };
        ready(scdc.update_tmds_config(SinkTmdsConfig::new(true, true))).unwrap();
        assert_eq!(
            ready(scdc.read_tmds_config()).unwrap().raw,
            codec::update_tmds_config_byte(TMDS_CONFIG_OTHER_BITS, both),
            "the other bits kept, the byte reported"
        );

        // Two different settings through each method, so neither can pass a fixed one.
        for (scrambling, ratio) in [(true, false), (false, true)] {
            let config = SinkTmdsConfig::new(scrambling, ratio);
            let bits = TmdsConfig {
                scrambling_enable: scrambling,
                high_tmds_clock_ratio: ratio,
            };

            ready(scdc.write_tmds_config(config)).unwrap();
            let read = ready(scdc.read_tmds_config()).unwrap();
            assert_eq!(read.config, config);
            assert_eq!(read.raw, codec::encode_tmds_config(bits), "written whole");

            // Reset first, so the update has a change to make.
            ready(scdc.write_tmds_config(SinkTmdsConfig::new(false, false))).unwrap();
            ready(scdc.update_tmds_config(config)).unwrap();
            assert_eq!(ready(scdc.read_tmds_config()).unwrap().config, config);
        }
        let status = ready(scdc.read_scrambling_status()).unwrap();
        assert_eq!(
            status.set,
            codec::decode_scrambler_status(0x81).scrambling_active
        );
        assert_eq!(status.raw(), 0x81);
        ready(scdc.write_tmds_config(SinkTmdsConfig::new(false, false))).unwrap();
    }

    /// The registers `exercise` leaves behind.
    fn assert_exercised(sink: &Sink) {
        let neither = TmdsConfig {
            scrambling_enable: false,
            high_tmds_clock_ratio: false,
        };
        assert_eq!(
            sink.source_versions, 0x0203,
            "both Source_Versions, in order"
        );
        assert_eq!(sink.regs[usize::from(CONFIG_1)], 0, "Config_1 cleared");
        assert_eq!(
            sink.regs[usize::from(UPDATE_0)],
            other_flags(),
            "only FLT_update cleared"
        );
        assert_eq!(
            sink.regs[usize::from(TMDS_CONFIG)],
            codec::encode_tmds_config(neither),
            "TMDS_Config written whole"
        );
    }

    #[test]
    fn every_method_goes_through_the_client() {
        let mut scdc = Scdc::new(sink());
        exercise(&mut scdc);
        assert_exercised(&scdc.into_transport());
    }

    #[test]
    fn a_borrowed_client_forwards_every_call() {
        let mut scdc = Scdc::new(sink());
        let mut borrowed = &mut scdc;
        exercise(&mut borrowed);
        assert_exercised(&scdc.into_transport());
    }

    #[test]
    fn the_send_client_forwards_every_call() {
        let mut scdc = SendScdc::new(Scdc::new(sink()));
        exercise(&mut scdc);
        assert_exercised(&scdc.into_scdc().into_transport());
    }

    #[test]
    fn a_borrowed_send_client_forwards_every_call() {
        let mut scdc = SendScdc::new(Scdc::new(sink()));
        let mut borrowed = &mut scdc;
        exercise(&mut borrowed);
        assert_exercised(&scdc.into_scdc().into_transport());
    }

    /// Every method through `scdc` returns the transport's error.
    fn every_method_fails<S: TmdsScdc<Error = CulvertError<DdcErrorKind>>>(scdc: &mut S) {
        let sink = SinkTmdsConfig::new(true, true);
        let nack = |e: CulvertError<DdcErrorKind>| e.kind() == NACK;
        let read_failed = |e| matches!(e, UpdateError::Read(e) if nack(e));
        assert!(ready(scdc.write_tmds_config(sink)).is_err_and(nack));
        assert!(ready(scdc.update_tmds_config(sink)).is_err_and(read_failed));
        assert!(ready(scdc.read_tmds_config()).is_err_and(nack));
        assert!(ready(scdc.read_scrambling_status()).is_err_and(nack));
        assert!(ready(scdc.read_sink_version()).is_err_and(nack));
        assert!(ready(scdc.write_source_version(1)).is_err_and(nack));
        assert!(ready(scdc.clear_frl_rate()).is_err_and(nack));
        assert!(ready(scdc.clear_flt_update()).is_err_and(read_failed));
    }

    #[test]
    fn every_client_returns_transport_errors() {
        let failing = || {
            let mut sink = Sink::new();
            sink.fail_from = 0;
            Scdc::new(sink)
        };
        every_method_fails(&mut failing());
        every_method_fails(&mut &mut failing());
        every_method_fails(&mut SendScdc::new(failing()));
        every_method_fails(&mut &mut SendScdc::new(failing()));
    }

    #[test]
    fn errors_carry_the_transport_kind_and_say_which_transfer_failed() {
        let mut failing = Sink::new();
        failing.fail_from = 0;
        let mut scdc = Scdc::new(failing);
        let error = ready(TmdsScdc::read_sink_version(&mut scdc)).unwrap_err();
        assert_eq!(error, CulvertError(ScdcError::Transport(NACK)));
        assert_eq!(error.kind(), NACK);
        assert!(matches!(
            ready(TmdsScdc::update_tmds_config(&mut scdc, SinkTmdsConfig::new(true, true))),
            Err(UpdateError::Read(e)) if e.kind() == NACK
        ));
        assert!(matches!(
            ready(TmdsScdc::clear_flt_update(&mut scdc)),
            Err(UpdateError::Read(e)) if e.kind() == NACK
        ));

        // The read passes, the write fails.
        let mut after_read = Sink::new();
        after_read.regs[usize::from(UPDATE_0)] = flt_update();
        after_read.fail_from = 1;
        let mut scdc = Scdc::new(after_read);
        assert!(matches!(
            ready(TmdsScdc::clear_flt_update(&mut scdc)),
            Err(UpdateError::Write(e)) if e.kind() == NACK
        ));
        let mut after_read = Sink::new();
        after_read.regs[usize::from(TMDS_CONFIG)] = TMDS_CONFIG_OTHER_BITS;
        after_read.fail_from = 1;
        let mut scdc = Scdc::new(after_read);
        assert!(matches!(
            ready(TmdsScdc::update_tmds_config(&mut scdc, SinkTmdsConfig::new(true, true))),
            Err(UpdateError::Write(e)) if e.kind() == NACK
        ));
        assert_eq!(
            scdc.into_transport().regs[usize::from(TMDS_CONFIG)],
            TMDS_CONFIG_OTHER_BITS,
            "nothing written"
        );
    }

    #[test]
    fn the_transport_reads_blocks_as_a_sink_would() {
        let mut sink = Sink::new();
        sink.regs[0x3E] = 0xAB;
        sink.regs[0x3F] = 0xCD;
        let mut buf = [0; 2];
        ready(SendScdcTransport::read_block(&sink, 0x3E, &mut buf)).unwrap();
        assert_eq!(buf, [0xAB, 0xCD]);
        sink.fail_from = 0;
        assert!(ready(SendScdcTransport::read_block(&sink, 0, &mut buf)).is_err());
    }
}
