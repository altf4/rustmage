//! Exact delve-payment facts on spells, entries and copied permanents.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let ix = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut other = scenario(Q);
    other.restore(&before).unwrap();
    other
        .apply_index(other.actor().unwrap(), other.revision(), ix)
        .unwrap();
    assert_eq!(before, g.snapshot());
    act(g, action);
    assert_eq!(other.snapshot(), g.snapshot());
}

const ALLOWED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_ABILITIES)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);
const RECEIVER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &authored::CardExtras {
        has_delve: true,
        ..authored::CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::DelvedCreatureKeywords(ALLOWED)],
    }],
    ..CardRules::EMPTY
};
fn start(g: &mut Game, id: CardId) {
    act(g, Action::AnnounceCast { card: id });
    act(g, Action::BeginDelve);
    act(g, Action::ChooseCastCost { clause: 0 });
}
fn copy(g: &mut Game, target: Target, mode: u16) {
    let card = put(g, P, "See Double", Zone::Hand);
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode });
    act(g, Action::ChooseTarget { target });
    pay(g);
    passes(g);
}
#[test]
fn historical_fuel_uses_only_paid_creatures_and_their_actual_hexproof_quality() {
    let receiver = Card::from_name("Gurmag Angler").unwrap();
    let _rules = fixture_rules::activate(&[(receiver, &RECEIVER)]);
    let mut g = scenario(P);
    let recipient = spawn(&mut g, P, receiver, Zone::Hand);
    let knight = put(&mut g, P, "Knight of Malice", Zone::Graveyard);
    let hawk = put(&mut g, P, "Vampire Nighthawk", Zone::Graveyard);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    let unpaid = put(&mut g, P, "Slippery Bogle", Zone::Graveyard);
    let alien = put(&mut g, Q, "Serra Angel", Zone::Graveyard);
    let before = g.snapshot();
    start(&mut g, recipient);
    let illegal = g.object_ref(alien);
    reject(&mut g, Action::ChooseDelver { object: illegal });
    for id in [knight, hawk, land] {
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseDelver { object });
        reject(&mut g, Action::ChooseDelver { object });
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    pay(&mut g);
    let expected = Keywords::FIRST_STRIKE
        .union(Keywords::FLYING)
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::LIFELINK)
        .union(Keywords::hexproof_from_color(ChoiceColor::White));
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().delved_keywords,
        expected
    );
    assert_eq!(g.object_view(unpaid).zone, Zone::Graveyard);
    g.move_object(knight, Zone::Hand);
    copy(&mut g, Target::Spell(recipient), 0);
    let token = g.state.stack.last().unwrap().source.unwrap().id;
    settle(&mut g);
    assert_eq!(g.keywords(recipient), expected);
    assert_eq!(g.keywords(token), expected);
    assert!(!g.keywords(recipient).contains(Keywords::HEXPROOF));
    copy(&mut g, Target::Card(recipient), 1);
    let copied = g.controlled_token_ids(P).find(|&id| id != token).unwrap();
    assert_eq!(g.keywords(copied), Keywords::NONE);
    let reference = g.object_ref(recipient);
    let mut removed = g.clone();
    removed.remove_abilities_exact(&[reference], reference, P, AnimationDuration::Permanent);
    assert_eq!(removed.keywords(recipient), Keywords::NONE);
    g.move_object(recipient, Zone::Exile);
    g.move_object(recipient, Zone::Battlefield);
    assert_ne!(reference, g.object_ref(recipient));
    assert_eq!(g.keywords(recipient), Keywords::NONE);
    g.restore(&before).unwrap();
    assert_eq!(g.object_view(knight).zone, Zone::Graveyard);
    assert_eq!(g.object_view(recipient).zone, Zone::Hand);
    cast(&mut g, recipient, None);
    settle(&mut g);
    assert_eq!(g.keywords(recipient), Keywords::NONE);
}
#[test]
fn only_allowed_intrinsic_keywords_are_donated() {
    const DONOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::DOUBLE_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::INDESTRUCTIBLE)
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE)
            .union(Keywords::HEXPROOF)
            .union(Keywords::MENACE)
            .union(Keywords::FLASH),
        ..CardRules::EMPTY
    };
    const OTHER: CardRules = CardRules {
        effect: Effect::Permanent,
        keywords: Keywords::FLYING,
        ..CardRules::EMPTY
    };
    let receiver = Card::from_name("Gurmag Angler").unwrap();
    let donor = Card::from_name("Grizzly Bears").unwrap();
    let other = Card::from_name("Glorious Anthem").unwrap();
    let _rules =
        fixture_rules::activate(&[(receiver, &RECEIVER), (donor, &DONOR), (other, &OTHER)]);
    let mut g = scenario(P);
    let recipient = spawn(&mut g, P, receiver, Zone::Hand);
    let fuel = [donor, other].map(|c| spawn(&mut g, P, c, Zone::Graveyard));
    start(&mut g, recipient);
    for id in fuel {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseDelver { object });
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(recipient), DONOR.keywords.intersection(ALLOWED));
}
