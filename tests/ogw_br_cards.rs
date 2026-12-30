//! Shared paid-action fixtures for the black and red OGW scenarios.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;
pub(super) const C: Mana = [0, 0, 0, 0, 0, 1];

pub(super) fn ogw(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    spawn(g, owner, Card::from_name(name).unwrap(), zone)
}

pub(super) fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = ogw(g, P, name, Zone::Hand);
    cast(g, card, target);
    card
}

pub(super) fn enter(g: &mut Game, name: &str) -> CardId {
    let card = play(g, name, None);
    settle(g);
    assert!(g.on_battlefield(card));
    card
}

pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

pub(super) fn cost(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

pub(super) fn finish_payment(g: &mut Game) {
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::PayCosts { .. } | Action::BeginOrderedCosts | Action::ChooseCastCost { .. }
            )
        });
    }
    panic!("costs unresolved: {:?}", g.state.pending);
}

pub(super) fn aim_at(target: Target) -> Action {
    Action::ChooseTarget { target }
}

pub(super) fn blockers(g: &mut Game, card: CardId) {
    g.begin_step(Step::BeginCombat);
    g.prepare_triggers();
    passes(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    passes(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn devoid_keeps_colorless_characteristics_and_the_printed_colored_price_across_zones() {
    for (name, color, symbols, generic) in [
        ("Bearer of Silence", colors::BLACK, 1, 1),
        ("Consuming Sinkhole", colors::RED, 1, 3),
        ("Dread Defiler", colors::BLACK, 1, 6),
        ("Eldrazi Aggressor", colors::RED, 1, 2),
        ("Eldrazi Obligator", colors::RED, 1, 2),
        ("Essence Depleter", colors::BLACK, 1, 2),
        ("Flaying Tendrils", colors::BLACK, 2, 1),
        ("Havoc Sower", colors::BLACK, 1, 3),
        ("Immobilizer Eldrazi", colors::RED, 1, 1),
        ("Inverter of Truth", colors::BLACK, 2, 2),
        ("Kozilek's Return", colors::RED, 1, 2),
        ("Kozilek's Shrieker", colors::BLACK, 1, 2),
        ("Kozilek's Translator", colors::BLACK, 1, 4),
        ("Maw of Kozilek", colors::RED, 1, 3),
        ("Oblivion Strike", colors::BLACK, 1, 3),
        ("Reality Hemorrhage", colors::RED, 1, 1),
        ("Reaver Drone", colors::BLACK, 1, 0),
        ("Sifter of Skulls", colors::BLACK, 1, 3),
        ("Sky Scourer", colors::BLACK, 1, 1),
        ("Slaughter Drone", colors::BLACK, 1, 1),
        ("Unnatural Endurance", colors::BLACK, 1, 0),
        ("Visions of Brutality", colors::BLACK, 1, 1),
        ("Witness the End", colors::BLACK, 1, 3),
    ] {
        let definition = Card::from_name(name).unwrap();
        assert!(definition.has_devoid(), "{name}");
        assert_eq!(definition.colors(), 0, "{name}");
        assert_eq!(definition.color_identity(), color, "{name}");
        let mut mana = [0; 6];
        mana[if color == colors::RED { 3 } else { 2 }] = symbols;
        assert_eq!(definition.cost(), (mana, generic), "{name}");
        let mut g = scenario(P);
        for zone in [Zone::Library, Zone::Hand, Zone::Graveyard, Zone::Exile] {
            let id = spawn(&mut g, P, definition, zone);
            assert_eq!(g.object_view(id).colors, 0, "{name} in {zone:?}");
        }
    }
}
