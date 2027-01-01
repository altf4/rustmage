//! Bestow uses the printed mana value and a single permanent through detachment.
use crate::{
    forks::{aim, branch},
    passes,
    support::*,
};
use ChoiceColor::{Black, Blue, Green, Red, White};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn announcement(g: &Game, card: CardId) -> Action {
    let (_, cost) = g.object_view(card).card.bestow().unwrap();
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Bestow,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

pub(super) fn bestow(g: &mut Game, card: CardId, host: CardId) {
    let action = announcement(g, card);
    act(g, action);
    aim(g, Target::Card(host));
    pay(g);
}

#[test]
fn bestow_costs_bodies_and_grants_survive_stale_targets_and_detachment() {
    let archon = Keywords::FLYING.union(Keywords::FIRST_STRIKE);
    // The two generic prices are followed by the colored symbols of both costs.
    // For Nighthowler, each player starts with one creature card in the graveyard.
    #[rustfmt::skip]
    let cases = [
        ("Celestial Archon",     "Archon",      3, 5, &[White; 2][..], (4, 4), archon),
        ("Heliod's Emissary",    "Elk",         3, 6, &[White],        (3, 3), Keywords::NONE),
        ("Hopeful Eidolon",      "Spirit",      0, 3, &[White],        (1, 1), Keywords::LIFELINK),
        ("Observant Alseid",     "Nymph",       2, 4, &[White],        (2, 2), Keywords::VIGILANCE),
        ("Nimbus Naiad",         "Nymph",       2, 4, &[Blue],         (2, 2), Keywords::FLYING),
        ("Thassa's Emissary",    "Crab",        3, 5, &[Blue],         (3, 3), Keywords::NONE),
        ("Baleful Eidolon",      "Spirit",      1, 4, &[Black],        (1, 1), Keywords::DEATHTOUCH),
        ("Cavern Lampad",        "Nymph",       3, 5, &[Black],        (2, 2), Keywords::NONE),
        ("Erebos's Emissary",    "Snake",       3, 5, &[Black],        (3, 3), Keywords::NONE),
        ("Nighthowler",          "Horror",      1, 2, &[Black; 2],     (2, 2), Keywords::NONE),
        ("Purphoros's Emissary", "Ox",          3, 6, &[Red],          (3, 3), Keywords::MENACE),
        ("Spearpoint Oread",     "Nymph",       2, 5, &[Red],          (2, 2), Keywords::FIRST_STRIKE),
        ("Boon Satyr",           "Satyr",       1, 3, &[Green; 2],     (4, 2), Keywords::FLASH),
        ("Leafcrown Dryad",      "Nymph Dryad", 1, 3, &[Green],        (2, 2), Keywords::REACH),
        ("Nylea's Emissary",     "Cat",         3, 5, &[Green],        (3, 3), Keywords::TRAMPLE),
    ];
    for (name, types, normal, bestowed, symbols, body, abilities) in cases {
        let mut g = scenario(P);
        if name == "Nighthowler" {
            for owner in [P, Q] {
                put(&mut g, owner, "Grizzly Bears", Zone::Graveyard);
            }
        }
        let card = put(&mut g, P, name, Zone::Hand);
        let physical = g.object_view(card).card;
        let mv = u64::from(normal) + symbols.len() as u64;
        let cost = ManaCost::with_symbols(bestowed, symbols);
        assert_eq!(physical.bestow().unwrap().1, cost, "{name}");
        let action = announcement(&g, card);
        reject(&mut g, action.clone());

        let devotion = |game: &Game| {
            game.stat_value(StatValue::Devotion(symbols[0]), game.object_ref(card), P)
        };
        let creature = |game: &Game| {
            let view = game.object_view(card);
            assert_eq!(view.zone, Zone::Battlefield, "{name}");
            assert_eq!(view.kinds, CREATURE_KIND | ENCHANTMENT_KIND, "{name}");
            assert!(
                types.split_whitespace().all(|ty| view.has_subtype(ty)),
                "{name}"
            );
            assert!(
                !view.has_subtype("Aura") && view.attached_to.is_none() && !view.tapped,
                "{name}"
            );
            assert_eq!(stats(game, card), body, "{name}");
            assert_eq!(game.keywords(card), abilities, "{name}");
            assert_eq!(devotion(game), symbols.len() as i128, "{name}");
        };

        let mut ordinary = g.clone();
        let mut mana = cost.colored;
        mana[5] = normal;
        ordinary.state.players[0].mana = mana;
        ordinary.state.players[0].mana[symbols[0].index()] -= 1;
        ordinary.state.players[0].mana[5] += 1;
        reject(&mut ordinary, Action::AnnounceCast { card });
        ordinary.state.players[0].mana = mana;
        cast(&mut ordinary, card, None);
        assert_eq!(ordinary.state.players[0].mana, [0; 6], "{name}");
        assert_eq!(ordinary.state.stack[0].mana_value(), mv, "{name}");
        assert_eq!(
            ordinary.object_view(card).kinds,
            CREATURE_KIND | ENCHANTMENT_KIND
        );
        settle(&mut ordinary);
        creature(&ordinary);

        let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        mana[5] = bestowed;
        g.state.players[0].mana = mana;
        g.state.players[0].mana[5] -= 1;
        reject(&mut g, action.clone());
        g.state.players[0].mana = mana;
        branch(&mut g, action);
        aim(&mut g, Target::Card(host));
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6], "{name}");
        assert_eq!(g.state.stack[0].mana_value(), mv, "{name}");
        assert_eq!(g.object_view(card).kinds, ENCHANTMENT_KIND);
        assert!(g.object_view(card).has_subtype("Aura"));

        let mut stale = g.clone();
        stale.move_object(host, Zone::Exile);
        stale.move_object(host, Zone::Battlefield);
        settle(&mut stale);
        creature(&stale);
        assert_eq!(stats(&stale, host), (2, 2));

        settle(&mut g);
        assert_eq!(g.object_view(card).controller, P);
        assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
        assert!(!g.is_creature(card));
        assert_eq!(devotion(&g), symbols.len() as i128, "{name}");
        assert_eq!(stats(&g, host), (2 + body.0, 2 + body.1), "{name}");
        let grant = if name == "Boon Satyr" {
            Keywords::NONE
        } else {
            abilities
        };
        assert_eq!(g.keywords(host), grant, "{name}");
        let same = g.object_ref(card);
        g.state.objects[host as usize].tapped = true;
        g.move_object(host, Zone::Exile);
        g.state_based_actions();
        assert_eq!(g.object_ref(card), same);
        creature(&g);
    }
}

#[test]
fn boon_satyr_has_flash_in_either_form_and_only_the_aura_gets_the_reduction() {
    let mut g = scenario(Q);
    let hero = put(&mut g, P, "Hero of Iroas", Zone::Battlefield);
    let satyr = put(&mut g, P, "Boon Satyr", Zone::Hand);
    act(&mut g, Action::Pass);
    let mut normal = g.clone();
    normal.state.players[0].mana = [0, 0, 0, 0, 2, 0];
    reject(&mut normal, Action::AnnounceCast { card: satyr });
    normal.state.players[0].mana[5] = 1;
    cast(&mut normal, satyr, None);
    settle(&mut normal);
    assert_eq!(stats(&normal, satyr), (4, 2));
    assert_eq!(stats(&normal, hero), (2, 2));

    g.state.players[0].mana = [0, 0, 0, 0, 2, 2];
    bestow(&mut g, satyr, hero);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, hero), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (7, 5));
    assert!(!g.keywords(hero).contains(Keywords::FLASH));
}

#[test]
fn nighthowler_counts_creature_cards_in_both_graveyards_only_while_in_play() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let howler = put(&mut g, P, "Nighthowler", Zone::Hand);
    let ally = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    put(&mut g, Q, "Forest", Zone::Graveyard);
    assert_eq!(
        (g.object_view(howler).power, g.object_view(howler).toughness),
        (0, 0)
    );
    bestow(&mut g, howler, host);
    settle(&mut g);
    assert_eq!(stats(&g, host), (3, 3));
    g.move_object(ally, Zone::Exile);
    g.state_based_actions();
    assert_eq!(stats(&g, host), (2, 2));
    assert_eq!(g.object_view(howler).attached_to, Some(g.object_ref(host)));
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(stats(&g, howler), (1, 1));
    g.move_object(ally, Zone::Graveyard);
    assert_eq!(stats(&g, howler), (2, 2));
    g.move_object(host, Zone::Hand);
    assert_eq!(stats(&g, howler), (1, 1));
    g.move_object(ally, Zone::Hand);
    g.state_based_actions();
    assert_eq!(g.object_view(howler).zone, Zone::Graveyard);
    assert_eq!(
        (g.object_view(howler).power, g.object_view(howler).toughness),
        (0, 0)
    );
}

#[test]
fn hopeful_eidolon_changes_legal_targets_as_an_aura_and_returns_as_a_creature() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let eidolon = put(&mut g, P, "Hopeful Eidolon", Zone::Hand);
    let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
    let mut ordinary = g.clone();
    cast(&mut ordinary, eidolon, None);
    act(&mut ordinary, Action::Pass);
    cast(&mut ordinary, counter, Some(Target::Spell(eidolon)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(eidolon).zone, Zone::Graveyard);

    bestow(&mut g, eidolon, host);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: counter });
    settle(&mut g);
    let mut removal = g.clone();
    let murder = put(&mut removal, P, "Murder", Zone::Hand);
    act(&mut removal, Action::AnnounceCast { card: murder });
    reject(
        &mut removal,
        Action::ChooseTarget {
            target: Target::Card(eidolon),
        },
    );
    let destroy = put(&mut g, P, "Disenchant", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(eidolon)));
    settle(&mut g);
    assert_eq!(g.object_view(eidolon).zone, Zone::Graveyard);
    assert_eq!(stats(&g, host), (2, 2));
    assert!(!g.keywords(host).contains(Keywords::LIFELINK));

    let return_spell = put(&mut g, P, "Zombify", Zone::Hand);
    cast(&mut g, return_spell, Some(Target::Card(eidolon)));
    settle(&mut g);
    assert_eq!(
        g.object_view(eidolon).kinds,
        CREATURE_KIND | ENCHANTMENT_KIND
    );
    assert!(g.object_view(eidolon).attached_to.is_none());
    assert_eq!(stats(&g, eidolon), (1, 1));
    assert_eq!(stats(&g, host), (2, 2));
}
