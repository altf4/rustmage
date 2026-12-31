//! Linked exile ends after the entire departure event, including replacement tokens.
use crate::{iko::branch, support::*};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const ZOMBIE: Card = Card::from_catalogue_id(5258);
const EXILE: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    extras: &CardExtras {
        zone_replacement: Some(
            ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(ZOMBIE),
        ),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn sweep(g: &mut Game, p: Player, name: &str) -> CardId {
    put(g, p, "Grizzly Bears", Zone::Battlefield);
    put(g, p, "Renata, Called to the Hunt", Zone::Battlefield);
    let hole = put(g, p.other(), "Portable Hole", Zone::Battlefield);
    let linked = put(g, p, name, Zone::Exile);
    let source = g.object_ref(hole);
    let exiled = g.object_ref(linked);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source,
        exiled,
        return_zone: Zone::Battlefield,
    });
    put(g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(g, p, "Planar Cleansing", Zone::Hand);
    cast(g, spell, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
    linked
}

#[test]
fn a_returning_observer_misses_the_replacement_token_but_sees_subsequent_entries() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let observer = sweep(&mut g, p, "Impassioned Orator");
    settle(&mut g);
    assert!(g.on_battlefield(observer));
    assert_eq!(g.controlled_token_ids(p).count(), 1);
    assert_eq!(g.state.players[p.index()].life, 20);
    let other = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, other, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
}

#[test]
fn a_linked_entry_choice_waits_for_tokens_and_survives_replacement_ordering() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXILE)]);
    for (p, ordered) in [(Player::P0, false), (Player::P1, true)] {
        let mut g = scenario(p);
        let provider = ordered.then(|| {
            let id = put(&mut g, p, "Mondrak, Glory Dominus", Zone::Battlefield);
            put(&mut g, p, "Doubling Season", Zone::Battlefield);
            g.object_ref(id)
        });
        let mimic = sweep(&mut g, p, "Metallic Mimic");
        if let Some(source) = provider {
            assert_eq!(g.object_view(mimic).zone, Zone::Exile);
            assert_eq!(g.controlled_token_ids(p).count(), 0);
            branch(&mut g, Action::ChooseReplacement { source, ability: 0 });
        }
        let tokens: Vec<_> = g.controlled_token_ids(p).collect();
        assert_eq!(tokens.len(), if ordered { 4 } else { 1 });
        assert_eq!(g.object_view(mimic).zone, Zone::Exile);
        assert_eq!(g.actor(), Some(p));
        let before = g.snapshot();
        let choose = |name| Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed(name)),
        };
        branch(&mut g, choose("Zombie"));
        settle(&mut g);
        assert!(g.on_battlefield(mimic) && g.has_subtype(mimic, "Zombie"));
        assert_eq!(g.controlled_token_ids(p).collect::<Vec<_>>(), tokens);
        g.restore(&before).unwrap();
        branch(&mut g, choose("Bear"));
        settle(&mut g);
        assert!(g.on_battlefield(mimic) && g.has_subtype(mimic, "Bear"));
        assert!(!g.has_subtype(mimic, "Zombie"));
        assert_eq!(g.controlled_token_ids(p).collect::<Vec<_>>(), tokens);
        assert!(g.state.exile_links.is_empty());
    }
}
