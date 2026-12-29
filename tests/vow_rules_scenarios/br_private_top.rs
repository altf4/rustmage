use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LookAtLibraryTops(PlayerSet::Controller),
            Instruction::may_if(OptionalCondition::LibraryNotEmpty, 1),
            Instruction::RevealTopToHandLoseManaValue(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn top_card_stays_private_on_decline_and_becomes_public_and_costs_its_mana_value_on_acceptance() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &LOOK)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let top = put(&mut game, p, "Hill Giant", Zone::Library);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let object = game.object_ref(top);
    cast(&mut game, spell, None);
    assert!(game.observe(p).known_library_top[p.index()].is_none());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.observe(p).known_library_top[p.index()].unwrap().object,
        object
    );
    assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    assert!(game.observe(p.other()).last_library_reveal.is_none());
    let saved = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(top).zone, Zone::Library);
    assert_eq!(declined.state.players[p.index()].life, 20);
    assert!(declined.observe(p.other()).last_library_reveal.is_none());
    let action = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, game.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    let other = game.observe(p.other());
    let seen = other.last_library_reveal.unwrap().revealed;
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, game.object_view(top).card)
    );
    assert!(other.known_hand.contains(&game.object_ref(top)));
    assert_eq!(game.state.players[p.index()].life, 16);
    game.restore(&saved).unwrap();
    assert!(game.observe(p.other()).last_library_reveal.is_none());
    assert_eq!(game.object_ref(top), object);
}
