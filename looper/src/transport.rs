//! Where the music is: a MIDI clock, the P-6's or the app's own, counted
//! from its Start.
//!
//! Adapted from p6-motion's `transport.rs`, without its own clock: the
//! ticks come from outside.

/// MIDI clock ticks a beat.
pub const TICKS_PER_BEAT: u32 = 24;

/// Ticks a bar of 4/4.
pub const TICKS_PER_BAR: u32 = TICKS_PER_BEAT * 4;

/// The tempo until the P-6's clock is heard, in beats a minute.
const DEFAULT_BPM: u64 = 120;

/// A gap between ticks longer than this, in microseconds, isn't taken as
/// the tempo: a quarter of a second is a tick at 10 bpm.
const CLOCK_LOST_US: u64 = 250_000;

/// How many ticks the tempo's measured over: two beats. Each reaches the app
/// up to half a millisecond early or late, which over a few of them is a
/// beat a minute at a fast tempo; over two beats, about a tenth.
const TEMPO_TICKS: usize = 2 * TICKS_PER_BEAT as usize;

/// Follows the P-6's clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transport {
    /// Whether the P-6 is playing (it sent Start, and no Stop since).
    playing: bool,
    /// The last tick since Start: its position and time, in microseconds.
    last: Option<(u32, u64)>,
    /// The time of the last tick heard, playing or not.
    last_tick_us: Option<u64>,
    /// The time between ticks, in microseconds × 16, smoothed: close behind
    /// the clock, for when notes are due.
    interval: u64,
    /// The times of the last [`TEMPO_TICKS`] ticks, each at its count's
    /// place, round and round, and how many there have been.
    times: [u64; TEMPO_TICKS],
    count: usize,
    /// A beat's length, in microseconds × 16, over those ticks: steadier
    /// than `interval`, for the tempo.
    beat: u64,
    /// The last bar's first tick: its position, time and the tick's length
    /// then, in microseconds. Where a screen can count from until the next.
    bar: Option<(u32, u64, u64)>,
}

impl Default for Transport {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport {
    /// At the default tempo, the P-6 not playing.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            playing: false,
            last: None,
            last_tick_us: None,
            interval: 60_000_000 / (DEFAULT_BPM * TICKS_PER_BEAT as u64) * 16,
            times: [0; TEMPO_TICKS],
            count: 0,
            beat: 60_000_000 / DEFAULT_BPM * 16,
            bar: None,
        }
    }

    /// The P-6 started playing (Start or Continue: it takes both as Start).
    /// The next tick is position 0.
    pub const fn start(&mut self) {
        self.playing = true;
        self.last = None;
        self.bar = None;
    }

    /// The P-6 stopped.
    pub const fn stop(&mut self) {
        self.playing = false;
        self.last = None;
        self.bar = None;
    }

    /// Whether the clock runs.
    #[must_use]
    pub const fn playing(&self) -> bool {
        self.playing
    }

    /// The time between ticks, in microseconds.
    #[must_use]
    pub const fn tick_us(&self) -> u64 {
        self.interval / 16
    }

    /// The tempo, in beats a minute, to the nearest: the P-6's, or the
    /// last it had.
    #[must_use]
    pub fn bpm(&self) -> u32 {
        (self.bpm_tenths() + 5) / 10
    }

    /// The tempo, in tenths of a beat a minute.
    #[must_use]
    pub fn bpm_tenths(&self) -> u32 {
        // The beat is in sixteenths of a microsecond.
        let beat = self.beat.max(1);
        u32::try_from((9_600_000_000 + beat / 2) / beat).unwrap_or(0)
    }

    /// The last tick's position since Start, while playing.
    #[must_use]
    pub fn position(&self) -> Option<u32> {
        self.last.map(|(position, _)| position)
    }

    /// The last bar's first tick, while playing: its position, time and the
    /// tick's length then, in microseconds.
    #[must_use]
    pub const fn bar(&self) -> Option<(u32, u64, u64)> {
        self.bar
    }

    /// A tick of the P-6's clock, at `now_us`: its position if the P-6 is
    /// playing, counted in ticks from Start.
    pub fn clock(&mut self, now_us: u64) -> Option<u32> {
        if let Some(last) = self.last_tick_us {
            let gap = now_us.saturating_sub(last);
            if gap < CLOCK_LOST_US {
                // An eighth of the way to each new interval: steady against
                // jitter, and a tempo change is followed within a beat.
                self.interval = (self.interval * 7 + gap * 16) / 8;
            } else {
                // Measured afresh from here: not over the gap.
                self.count = 0;
            }
        }
        self.last_tick_us = Some(now_us);
        self.measure(now_us);
        if !self.playing {
            return None;
        }
        let position = self.last.map_or(0, |(position, _)| position + 1);
        self.last = Some((position, now_us));
        if position.is_multiple_of(TICKS_PER_BAR) {
            self.bar = Some((position, now_us, self.tick_us()));
        }
        Some(position)
    }

    /// Measures the tempo again with a tick at `now_us`: over the last
    /// [`TEMPO_TICKS`], or as many as there are from a beat on; the tempo
    /// stays as it was until then, as over a few it swings.
    fn measure(&mut self, now_us: u64) {
        let place = self.count % TEMPO_TICKS;
        let ticks = self.count.min(TEMPO_TICKS);
        // The oldest is where this one goes, once they're all there.
        let oldest = self.times[if self.count < TEMPO_TICKS { 0 } else { place }];
        if ticks >= TICKS_PER_BEAT as usize {
            let us = now_us.saturating_sub(oldest);
            self.beat = us * 16 * u64::from(TICKS_PER_BEAT) / ticks as u64;
        }
        self.times[place] = now_us;
        self.count += 1;
    }

    /// The tick nearest `now_us`, while playing: where a note that arrives
    /// between ticks belongs. Between Start and the first tick, 0.
    #[must_use]
    pub fn position_at(&self, now_us: u64) -> Option<u32> {
        if !self.playing {
            return None;
        }
        let Some((position, at)) = self.last else {
            return Some(0);
        };
        let tick = self.tick_us().max(1);
        // Before the last tick too: a note stamped late, moved back.
        let ticks = |us: u64| u32::try_from((us + tick / 2) / tick).unwrap_or(u32::MAX);
        Some(if now_us >= at {
            position.saturating_add(ticks(now_us - at))
        } else {
            position.saturating_sub(ticks(at - now_us))
        })
    }

    /// When the tick at `position` is due, from the last tick and the tempo.
    #[must_use]
    pub fn time_of(&self, position: u32) -> Option<u64> {
        let (last, at) = self.last?;
        Some(at + u64::from(position.saturating_sub(last)) * self.tick_us())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tick's length at 120 bpm.
    const TICK: u64 = 20_833;

    #[test]
    fn the_clock_counts_from_start() {
        let mut transport = Transport::new();
        assert_eq!(transport.clock(0), None, "not playing yet");
        transport.start();
        let positions: [_; 3] = core::array::from_fn(|i| transport.clock(TICK * (i as u64 + 1)));
        assert_eq!(positions, [Some(0), Some(1), Some(2)]);
        transport.stop();
        assert_eq!(transport.clock(TICK * 4), None);
    }

    #[test]
    fn the_tempo_follows_the_ticks() {
        let mut transport = Transport::new();
        transport.start();
        // 90 bpm: a tick every 27.8 ms.
        (0..200).for_each(|i| _ = transport.clock(i * 27_778));
        assert_eq!(transport.bpm(), 90);
    }

    #[test]
    fn the_tempo_is_measured_afresh_after_the_clock_was_lost() {
        let mut transport = Transport::new();
        (0..100).for_each(|i| _ = transport.clock(i * TICK));
        assert_eq!(transport.bpm(), 120);
        // Unplugged ten seconds, then back at 90 bpm.
        (0..=24).for_each(|i| _ = transport.clock(12_000_000 + i * 27_778));
        assert_eq!(transport.bpm(), 90);
    }

    #[test]
    fn the_tempo_waits_for_a_beat_of_ticks() {
        let mut transport = Transport::new();
        // The first two at once, the rest at 90 bpm: no tempo from so few.
        transport.clock(0);
        for i in 0..23 {
            transport.clock(i * 27_778);
            assert_eq!(transport.bpm(), 120, "tick {i}");
        }
        (23..60).for_each(|i| _ = transport.clock(i * 27_778));
        assert_eq!(transport.bpm(), 90);
    }

    #[test]
    fn a_note_between_ticks_belongs_to_the_nearest() {
        let mut transport = Transport::new();
        transport.start();
        assert_eq!(transport.position_at(5), Some(0), "before the first tick");
        transport.clock(1_000_000);
        assert_eq!(transport.position_at(1_000_000 + TICK / 3), Some(0));
        assert_eq!(transport.position_at(1_000_000 + TICK * 2 / 3), Some(1));
    }

    #[test]
    fn a_time_before_the_last_tick_counts_back() {
        let mut transport = Transport::new();
        transport.start();
        (0..=20).for_each(|i| _ = transport.clock(1_000_000 + i * TICK));
        let at = |tick: u64| 1_000_000 + tick * TICK;
        assert_eq!(transport.position_at(at(18) + 100), Some(18));
        assert_eq!(transport.position_at(at(21) + 100), Some(21));
        assert_eq!(transport.position_at(0), Some(0));
    }

    #[test]
    fn each_bar_marks_where_to_count_from() {
        let mut transport = Transport::new();
        transport.start();
        (0..100).for_each(|i| _ = transport.clock(1_000_000 + i * TICK));
        assert_eq!(transport.bar(), Some((96, 1_000_000 + 96 * TICK, TICK)));
        transport.stop();
        assert_eq!(transport.bar(), None);
    }

    #[test]
    fn a_later_tick_is_due_a_tick_apart() {
        let mut transport = Transport::new();
        transport.start();
        transport.clock(1_000_000);
        assert_eq!(
            transport.time_of(3),
            Some(1_000_000 + 3 * transport.tick_us())
        );
    }
}
