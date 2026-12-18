//! Caption cues merged into the time windows a note may link to.

use std::fmt;

use serde::Deserialize;

use crate::one_line;

/// Cues are merged into windows of roughly this many seconds.
const WINDOW_SECS: f64 = 20.0;

/// A raw caption cue: a json3 caption event, or ASR output in v2.
#[derive(Debug, Deserialize)]
#[serde(from = "Event")]
pub(crate) struct Cue {
    start: f64,
    text: String,
}

/// A json3 caption event. Events without text segments only position the captions.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Event {
    t_start_ms: f64,
    #[serde(default)]
    segs: Vec<Seg>,
}

#[derive(Deserialize)]
struct Seg {
    #[serde(default)]
    utf8: String,
}

impl From<Event> for Cue {
    fn from(event: Event) -> Self {
        Self {
            start: event.t_start_ms / 1000.0,
            text: event.segs.into_iter().map(|seg| seg.utf8).collect(),
        }
    }
}

/// Captions merged into [`WINDOW_SECS`] segments, sorted by start.
///
/// Segment starts are the only timestamps a note links to, so the model can't invent one.
#[derive(Debug)]
pub(crate) struct Transcript(Vec<Segment>);

#[derive(Debug)]
struct Segment {
    /// Whole seconds.
    start: u32,
    text: String,
}

impl Transcript {
    pub(crate) fn from_cues(mut cues: Vec<Cue>) -> Self {
        cues.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut segments: Vec<Segment> = Vec::new();
        for cue in cues {
            let text = one_line(&cue.text);
            if text.is_empty() {
                continue;
            }
            match segments.last_mut() {
                Some(seg) if cue.start - f64::from(seg.start) < WINDOW_SECS => {
                    seg.text.push(' ');
                    seg.text.push_str(&text);
                }
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "truncating to whole seconds is intended; the cast saturates on out-of-range input"
                )]
                _ => segments.push(Segment {
                    start: cue.start as u32,
                    text,
                }),
            }
        }
        Self(segments)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The start of the segment containing `t` seconds, or `None` if `t` is outside the video.
    pub(crate) fn snap(&self, t: f64) -> Option<u32> {
        let end = f64::from(self.0.last()?.start) + WINDOW_SECS;
        if !(0.0..end).contains(&t) {
            return None;
        }
        // A `t` before the first caption snaps to the first segment.
        let i = self.0.partition_point(|seg| f64::from(seg.start) <= t);
        self.0.get(i.saturating_sub(1)).map(|seg| seg.start)
    }
}

/// One `[t=SECONDS] text` line per segment: the form the model cites timestamps from.
impl fmt::Display for Transcript {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for seg in &self.0 {
            writeln!(f, "[t={}] {}", seg.start, seg.text)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transcript() -> Transcript {
        let cue = |start, text: &str| Cue {
            start,
            text: text.into(),
        };
        // Out of order on purpose: cues are sorted before merging.
        Transcript::from_cues(vec![
            cue(25.0, "d"),
            cue(0.0, "a"),
            cue(10.5, " b\n c "),
            cue(12.0, "\n"),
            cue(83.2, "e"),
        ])
    }

    #[test]
    fn merges_cues_into_windows() {
        assert_eq!(
            transcript().to_string(),
            "[t=0] a b c\n[t=25] d\n[t=83] e\n"
        );
    }

    #[test]
    fn snaps_to_segment_start_within_video() {
        let t = transcript();
        let snapped: Vec<_> = [0.0, 24.9, 30.0, 102.9, 103.0, -1.0, f64::NAN]
            .map(|s| t.snap(s))
            .into();
        assert_eq!(
            snapped,
            [Some(0), Some(0), Some(25), Some(83), None, None, None]
        );
        assert_eq!(Transcript(vec![]).snap(0.0), None);
    }
}
