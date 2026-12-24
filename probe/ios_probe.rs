use anki::collection::CollectionBuilder;
use anki::prelude::*;
use anki::scheduler::answering::{CardAnswer, Rating};

fn main() -> anki::error::Result<()> {
    let dir = std::env::temp_dir().join(format!("ankiprobe{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut col = CollectionBuilder::new(dir.join("collection.anki2")).build()?;
    println!("collection opened, version {}", anki::version::version());
    let nt = col.get_notetype_by_name("Basic")?.unwrap();
    let mut note = nt.new_note();
    note.set_field(0, "Kalın bağırsak uzunluğu?")?;
    note.set_field(1, "Yaklaşık 1,5 m")?;
    col.add_note(&mut note, DeckId(1))?;
    let queued = col.get_next_card()?.expect("card due");
    let id = queued.card.id();
    let shown = col.render_existing_card(id, false, false)?;
    println!("question: {}", shown.question());
    col.answer_card(&mut CardAnswer {
        card_id: id,
        current_state: queued.states.current,
        new_state: queued.states.good,
        rating: Rating::Good,
        answered_at: TimestampMillis::now(),
        milliseconds_taken: 1500,
        custom_data: None,
        from_queue: true,
    })?;
    println!("answered, sqlite+scheduler OK");
    col.close(None)?;
    Ok(())
}
