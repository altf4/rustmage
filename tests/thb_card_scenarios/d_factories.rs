//! Printed TTHB tokens, including the four shared factories.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::Card, engine::*};

#[test]
fn the_shared_human_soldier_has_no_rules_abilities() {
    let p = Player::P0;
    let mut g = scenario(p);
    let human = Card::from_catalogue_id(5241);
    g.create_tokens(p, human, 1, false);
    let id = g.controlled_token_ids(p).next().unwrap();
    let view = g.object_view(id);
    assert_eq!(view.card, human);
    assert!(view.has_subtype("Human") && view.has_subtype("Soldier"));
    assert!(
        !g.object_has_rules_abilities(id),
        "Human Soldier is a vanilla 1/1"
    );
}
