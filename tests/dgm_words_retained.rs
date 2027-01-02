//! Text in a resolving ability can define rules that outlive the source.
use crate::{
    activation,
    dgm_text_engine::{change, rules},
    flows,
    forks::branch,
    passes, pay_if_pending,
    support::*,
};
use BasicLandType::{Forest, Island, Mountain, Swamp};
use ChoiceColor::{Blue, Green, Red};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Command, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn next_main(g: &mut Game) {
    g.finish_cleanup();
    g.finish_cleanup();
    flows::advance(g, |game| game.state.step == Step::Main1);
    assert_eq!(g.actor(), Some(P));
}

fn emblem(g: &mut Game, name: &str, loyalty: u64, replacement: Action) -> ObjectRef {
    let walker = put(g, P, name, Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, loyalty);
    change(g, walker);
    branch(g, replacement);
    branch(g, activation(walker, 2));
    pay_if_pending(g);
    assert_eq!(g.object_view(walker).zone, Graveyard);
    assert!(g.object_view(walker).text_changes.is_empty());
    passes(g);
    let emblem = g
        .observe(Q)
        .objects
        .into_iter()
        .find(|row| row.zone == Command && row.card.is_emblem())
        .unwrap()
        .reference;
    next_main(g);
    emblem
}

#[test]
fn koths_emblem_still_triggers_for_forests_after_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = emblem(
        &mut g,
        "Koth, Fire of Resistance",
        7,
        Action::ReplaceLandWord {
            from: Mountain,
            to: Forest,
        },
    );
    let mut ordinary = g.clone();
    let card = put(&mut ordinary, P, "Mountain", Hand);
    branch(&mut ordinary, Action::PlayLand { card });
    assert_eq!(ordinary.state.pending, Pending::Priority);
    assert!(ordinary.state.stack.is_empty());

    let card = put(&mut g, P, "Forest", Hand);
    branch(&mut g, Action::PlayLand { card });
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    assert_eq!(g.state.stack[0].source.unwrap().object, source);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
}

#[test]
fn lilianas_emblem_grants_four_black_mana_to_islands_after_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let grantor = emblem(
        &mut g,
        "Liliana of the Dark Realms",
        6,
        Action::ReplaceLandWord {
            from: Swamp,
            to: Island,
        },
    );
    let island = put(&mut g, P, "Island", Battlefield);
    let swamp = put(&mut g, P, "Swamp", Battlefield);
    let opposing = put(&mut g, Q, "Island", Battlefield);
    let four = |source| Action::AnnounceGrantedManaTemplate {
        source,
        grantor,
        ability: 0,
        production: [0, 0, 4, 0, 0, 0],
    };
    for id in [swamp, opposing] {
        let action = four(g.object_ref(id));
        reject(&mut g, action);
    }
    let mut direct = g.clone();
    branch(&mut direct, four(g.object_ref(island)));
    pay(&mut direct);
    assert_eq!(direct.state.players[0].mana, [0, 0, 4, 0, 0, 0]);
    assert!(direct.object_view(island).tapped);
    let spell = put(&mut g, P, "Accursed Spirit", Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    let action = four(g.object_ref(island));
    branch(&mut g, action);
    pay(&mut g);
    pay_if_pending(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    assert!(g.object_view(island).tapped && !g.object_view(swamp).tapped);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn kaitos_emblem_searches_for_red_or_black_creatures_after_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    emblem(
        &mut g,
        "Kaito Shizuki",
        7,
        Action::ReplaceColorWord {
            from: Blue,
            to: Red,
        },
    );
    let attacker = put(&mut g, P, "Bear Cub", Battlefield);
    let blue = put(&mut g, P, "Wind Drake", Library);
    let red = put(&mut g, P, "Hill Giant", Library);
    let black = put(&mut g, P, "Typhoid Rats", Library);
    flows::attack(&mut g, attacker);
    flows::advance(&mut g, |game| {
        matches!(game.state.pending, Pending::EffectSearch { .. })
    });
    assert!(g.observe(Q).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: blue });
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: black })
    );
    branch(&mut g, Action::ChooseSearch { card: red });
    branch(&mut g, Action::FinishSearch);
    assert!(g.on_battlefield(red));
    assert_eq!(g.object_view(blue).zone, Library);
}

fn return_troll(g: &mut Game, change_word: Action, land: &str, wrong: &str) -> (CardId, CardId) {
    let troll = put(g, P, "Old-Growth Troll", Battlefield);
    let host = put(g, P, land, Battlefield);
    let other = put(g, P, wrong, Battlefield);
    let opposing = put(g, Q, land, Battlefield);
    change(g, troll);
    branch(g, change_word);
    let murder = put(g, P, "Murder", Hand);
    cast(g, murder, Some(Target::Card(troll)));
    passes(g);
    assert_eq!(g.object_view(troll).zone, Graveyard);
    passes(g);
    for id in [other, opposing] {
        let object = g.object_ref(id);
        reject(g, Action::ChooseAuraAttachment { object });
    }
    let object = g.object_ref(host);
    branch(g, Action::ChooseAuraAttachment { object });
    settle(g);
    next_main(g);
    assert_eq!(g.object_view(troll).attached_to, Some(object));
    assert!(!g.is_creature(troll));
    (troll, host)
}

#[test]
fn old_growth_troll_enchants_an_island_and_grants_double_green_after_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let (troll, host) = return_troll(
        &mut g,
        Action::ReplaceLandWord {
            from: Forest,
            to: Island,
        },
        "Island",
        "Forest",
    );
    let grantor = g.object_ref(troll);
    let spell = put(&mut g, P, "Nature's Rhythm", Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 0 });
    branch(
        &mut g,
        Action::TapGrantedMana {
            card: host,
            grantor,
            production: [0, 0, 0, 0, 2, 0],
        },
    );
    pay(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(host).tapped);
}

#[test]
fn old_growth_troll_grants_a_red_token_even_after_the_aura_and_land_leave() {
    let _rules = rules();
    let mut g = scenario(P);
    let (troll, host) = return_troll(
        &mut g,
        Action::ReplaceColorWord {
            from: Green,
            to: Red,
        },
        "Forest",
        "Island",
    );
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    let grantor = g.object_ref(troll);
    branch(&mut g, Action::AnnounceReturnedAuraAbility { grantor });
    pay(&mut g);
    for card in [host, troll] {
        assert_eq!(g.object_view(card).zone, Graveyard);
    }
    settle(&mut g);
    let token = g
        .observe(Q)
        .objects
        .into_iter()
        .find(|row| row.zone == Battlefield && row.is_token())
        .unwrap();
    assert!(
        token.tapped && token.has_subtype("Troll") && token.keywords.contains(Keywords::TRAMPLE)
    );
    assert_eq!(token.colors, colors::RED);
}
