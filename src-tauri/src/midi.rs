use std::collections::HashMap;

use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde::Serialize;

pub struct Note {
    pub time_us: u64,
    pub pitch: u8,
    pub part: usize,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Part {
    pub name: String,
    pub notes: usize,
    pub drums: bool,
}

pub struct Song {
    pub notes: Vec<Note>,
    pub parts: Vec<Part>,
    pub duration_us: u64,
}

enum Raw {
    Tempo(u32),
    On { pitch: u8, track: usize, channel: u8 },
}

pub fn parse(bytes: &[u8]) -> Result<Song, String> {
    let smf = Smf::parse(bytes).map_err(|e| format!("Arquivo MIDI inválido: {e}"))?;

    let mut raw: Vec<(u64, u8, Raw)> = Vec::new();
    let mut names = vec![String::new(); smf.tracks.len()];
    for (ti, track) in smf.tracks.iter().enumerate() {
        let mut tick = 0u64;
        for ev in track {
            tick += ev.delta.as_int() as u64;
            match ev.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => {
                    raw.push((tick, 0, Raw::Tempo(t.as_int())))
                }
                TrackEventKind::Meta(MetaMessage::TrackName(n)) if names[ti].is_empty() => {
                    names[ti] = String::from_utf8_lossy(n).trim().to_string()
                }
                TrackEventKind::Midi {
                    channel,
                    message: MidiMessage::NoteOn { key, vel },
                } if vel.as_int() > 0 => raw.push((
                    tick,
                    1,
                    Raw::On {
                        pitch: key.as_int(),
                        track: ti,
                        channel: channel.as_int(),
                    },
                )),
                _ => {}
            }
        }
    }
    raw.sort_by_key(|(tick, order, _)| (*tick, *order));

    let (ppq, fixed_us_per_tick) = match smf.header.timing {
        Timing::Metrical(p) => (p.as_int().max(1) as f64, None),
        Timing::Timecode(fps, sub) => (1.0, Some(1_000_000.0 / (fps.as_f32() as f64 * sub.max(1) as f64))),
    };

    let mut tempo = 500_000.0;
    let mut last_tick = 0u64;
    let mut us = 0.0f64;
    let mut part_of: HashMap<(usize, u8), usize> = HashMap::new();
    let mut part_keys: Vec<(usize, u8)> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    let mut notes = Vec::new();

    for (tick, _, ev) in raw {
        us += (tick - last_tick) as f64 * fixed_us_per_tick.unwrap_or(tempo / ppq);
        last_tick = tick;
        match ev {
            Raw::Tempo(t) => tempo = t as f64,
            Raw::On { pitch, track, channel } => {
                let part = *part_of.entry((track, channel)).or_insert_with(|| {
                    part_keys.push((track, channel));
                    counts.push(0);
                    part_keys.len() - 1
                });
                counts[part] += 1;
                notes.push(Note {
                    time_us: us as u64,
                    pitch,
                    part,
                });
            }
        }
    }

    if notes.is_empty() {
        return Err("Esse MIDI não tem nenhuma nota.".into());
    }

    let parts = part_keys
        .iter()
        .zip(counts)
        .map(|(&(track, channel), count)| {
            let channels_in_track = part_keys.iter().filter(|(t, _)| *t == track).count();
            let base = if names[track].is_empty() {
                format!("Faixa {}", track + 1)
            } else {
                names[track].clone()
            };
            let mut name = if channels_in_track > 1 {
                format!("{base} · canal {}", channel + 1)
            } else {
                base
            };
            let drums = channel == 9;
            if drums {
                name.push_str(" (bateria)");
            }
            Part {
                name,
                notes: count,
                drums,
            }
        })
        .collect();

    let duration_us = notes.last().map(|n| n.time_us).unwrap_or(0) + 500_000;
    Ok(Song {
        notes,
        parts,
        duration_us,
    })
}
