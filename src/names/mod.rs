pub mod adjectives;
pub mod nouns;

use rand::seq::SliceRandom;

use crate::db::queries::agents;

/// Generate a unique philosophical name like "stoic-axiom"
pub fn generate_name(conn: &rusqlite::Connection) -> String {
    let mut rng = rand::thread_rng();

    for _ in 0..10 {
        let adj = adjectives::ADJECTIVES.choose(&mut rng).unwrap();
        let noun = nouns::NOUNS.choose(&mut rng).unwrap();
        let name = format!("{}-{}", adj, noun);

        if agents::get_agent_by_name(conn, &name).is_none() {
            return name;
        }
    }

    // Fallback: append random suffix
    let adj = adjectives::ADJECTIVES.choose(&mut rng).unwrap();
    let noun = nouns::NOUNS.choose(&mut rng).unwrap();
    let suffix: u16 = rand::random::<u16>() % 10000;
    format!("{}-{}-{:04}", adj, noun, suffix)
}
