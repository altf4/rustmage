//! Paying with restrictions, a sacrifice, a triggered search and a random discard.
use super::d_library::{P, Q, passes, play, use_ability};
use crate::flows::{self, start_step};
use crate::support::*;
use crate::thb::{branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
const PRIEST: &str = "Slaughter-Priest of Mogis";
const GALLIA: &str = "Gallia of the Endless Dance";

#[test]
fn dalakos_can_pay_for_an_artifact_or_equip_but_neither_other_spells_nor_other_activations() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Dalakos, Crafter of Wonders", Zone::Battlefield);
    let card = put(&mut g, P, "Mirror Shield", Zone::Hand);
    let tool = put(&mut g, P, "Mirror Shield", Zone::Battlefield);
    let priest = put(&mut g, P, PRIEST, Zone::Battlefield);
    let spell = put(&mut g, P, "Bear Cub", Zone::Hand);
    let bearer = play(&mut g, "Bear Cub", None);
    settle(&mut g);
    g.state.players[P.index()].mana = [0; 6];
    let mana = Action::ActivateMana {
        card: id,
        ability: 0,
        production: [0, 0, 0, 0, 0, 2],
        payment: [0; 6],
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate(priest));
    let mut cast_artifact = g.clone();
    branch(&mut cast_artifact, Action::AnnounceCast { card });
    branch(&mut cast_artifact, mana.clone());
    pay(&mut cast_artifact);
    settle(&mut cast_artifact);
    assert!(cast_artifact.on_battlefield(card));
    assert_eq!(cast_artifact.state.players[P.index()].mana, [0; 6]);

    branch(&mut g, mana);
    assert!(g.object_view(id).tapped && g.state.stack.is_empty());
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 0, 2]);
    assert_eq!(
        g.observe(P).mana_lots[0].restriction,
        mana_lots::ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
    );
    reject(&mut g, activate(priest));
    let mut partial = g.clone();
    partial.state.players[P.index()].mana[4] = 1;
    reject(&mut partial, Action::AnnounceCast { card: spell });
    let grant = Keywords::FLYING.union(Keywords::HASTE);
    assert!(!g.keywords(bearer).contains(grant));
    use_ability(&mut g, tool, 0, &[Target::Card(bearer)]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.keywords(bearer).contains(grant));
    let mut moved = g.clone();
    moved.change_controller(moved.object_ref(bearer), Q);
    assert!(!moved.keywords(bearer).contains(grant));
    g.change_controller(g.object_ref(tool), Q);
    assert!(g.keywords(bearer).contains(grant));
    flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    let mut without = g.clone();
    without.move_object(tool, Zone::Hand);
    reject(&mut without, Action::Attack { card: bearer });
    branch(&mut g, Action::Attack { card: bearer });
}

#[test]
fn incarnation_requires_another_enchantment_then_finds_a_creature_exactly_one_larger() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Enigmatic Incarnation", Zone::Battlefield);
    let donor = put(&mut g, P, "Eidolon of Inspiration", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let body = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let [exact, small, large, wrong] = [
        "Hill Giant",
        "Warden of the Chained",
        "Victory's Envoy",
        "Day of Judgment",
    ]
    .map(|name| put(&mut g, P, name, Zone::Library));
    let mut off = g.clone();
    off.state.active = Q;
    start_step(&mut off, Step::End);
    assert!(off.state.stack.is_empty());
    start_step(&mut g, Step::End);
    passes(&mut g);
    let before = g.state.players[P.index()].library.clone();
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert!(decline.on_battlefield(donor));
    assert_eq!(decline.state.players[P.index()].library, before);
    for id in [source, body, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::Sacrifice { object });
    }
    let object = g.object_ref(donor);
    branch(&mut g, Action::Sacrifice { object });
    assert_eq!(g.object_view(donor).zone, Zone::Graveyard);
    assert!(g.observe(Q).search_choice.is_none());
    for card in [small, large, wrong] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    let mut fail = g.clone();
    branch(&mut fail, Action::FinishSearch);
    settle(&mut fail);
    assert_ne!(fail.state.players[P.index()].library, before);
    assert_eq!(fail.object_view(exact).zone, Zone::Library);
    branch(&mut g, Action::ChooseSearch { card: exact });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert!(g.on_battlefield(exact) && !g.object_view(exact).tapped);
}

#[test]
fn priest_uses_another_creature_or_an_enchantment_but_rewards_every_own_sacrifice() {
    let mut g = scenario(P);
    let id = put(&mut g, P, PRIEST, Zone::Battlefield);
    let land = put(&mut g, P, "Evolving Wilds", Zone::Battlefield);
    let body = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let enchantment = put(&mut g, P, "Underworld Breach", Zone::Battlefield);
    let mut fetch = g.clone();
    use_ability(&mut fetch, land, 0, &[]);
    passes(&mut fetch);
    assert_eq!(stats(&fetch, id), (4, 2));
    assert!(!fetch.keywords(id).contains(Keywords::FIRST_STRIKE));
    let mut changed = g.clone();
    play(&mut changed, "One with the Stars", Some(Target::Card(id)));
    settle(&mut changed);
    flows::announce_activation(&mut changed, id, 0);
    pay_card(&mut changed, id);
    pay(&mut changed);
    settle(&mut changed);
    assert_eq!(changed.object_view(id).zone, Zone::Graveyard);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    branch(&mut g, activate(id));
    for card in [id, other, land] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    for card in [body, enchantment] {
        let mut child = g.clone();
        pay_card(&mut child, card);
        pay(&mut child);
        assert_eq!(child.state.players[P.index()].mana, [0; 6]);
        assert_eq!(child.object_view(card).zone, Zone::Graveyard);
        assert_eq!(child.state.stack.len(), 2);
        passes(&mut child);
        assert_eq!(stats(&child, id), (4, 2));
        assert!(!child.keywords(id).contains(Keywords::FIRST_STRIKE));
        settle(&mut child);
        assert!(child.keywords(id).contains(Keywords::FIRST_STRIKE));
        child.finish_cleanup();
        assert_eq!(stats(&child, id), (2, 2));
        assert!(!child.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
}

fn declare(g: &mut Game, attackers: &[CardId]) {
    flows::advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    branch(g, Action::FinishAttackers);
}

#[test]
fn gallia_grants_other_satyrs_haste_and_a_bonus_and_only_counts_friendly_declarations() {
    let mut g = scenario(P);
    let id = play(&mut g, GALLIA, None);
    settle(&mut g);
    for p in [P, Q] {
        g.create_tokens(p, Card::from_catalogue_id(10350), 3, false);
    }
    let party: Vec<_> = g.controlled_token_ids(P).collect();
    let opposing: Vec<_> = g.controlled_token_ids(Q).collect();
    assert_eq!(stats(&g, id), (2, 2));
    assert!(g.keywords(id).contains(Keywords::HASTE));
    for &card in &party {
        assert!(g.keywords(card).contains(Keywords::HASTE));
        assert_eq!(stats(&g, card), (2, 2));
    }
    for &card in &opposing {
        assert!(!g.keywords(card).contains(Keywords::HASTE));
        assert_eq!(stats(&g, card), (1, 1));
    }
    let mut off = g.clone();
    off.finish_cleanup();
    declare(&mut off, &opposing);
    assert!(off.state.stack.is_empty());
    let mut two = g.clone();
    declare(&mut two, &[id, party[0]]);
    assert!(two.state.stack.is_empty());
    let mut gone = g.clone();
    gone.move_object(id, Zone::Hand);
    assert_eq!(stats(&gone, party[0]), (1, 1));
    assert!(!gone.keywords(party[0]).contains(Keywords::HASTE));
    declare(&mut g, &party);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 0);
}

#[test]
fn gallia_discards_randomly_once_then_draws_twice_and_declining_consumes_no_randomness() {
    let mut g = scenario(Q);
    put(&mut g, Q, GALLIA, Zone::Battlefield);
    let cards = ["Forest", "Hill Giant", "Opt"].map(|name| put(&mut g, Q, name, Zone::Hand));
    let attackers = [(); 4].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
    declare(&mut g, &attackers);
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.rng, g.state.rng);
    assert_eq!(decline.hand_count(Q), 3);
    let mut expected = g.state.rng;
    let chosen = cards[expected.below(3) as usize];
    let before = g.snapshot();
    let library = g.state.players[Q.index()].library.clone();
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(Q), 4);
    assert_eq!(g.state.rng, expected);
    for &card in library.iter().rev().take(2) {
        assert_eq!(g.object_view(card).zone, Zone::Hand);
    }
    let after = g.snapshot();
    g.restore(&before).unwrap();
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.snapshot(), after);
}

#[test]
fn nyxbloom_preserves_dalakos_restriction_on_all_six_mana() {
    let mut g = scenario(P);
    put(&mut g, P, "Nyxbloom Ancient", Zone::Battlefield);
    let id = put(&mut g, P, "Dalakos, Crafter of Wonders", Zone::Battlefield);
    let priest = put(&mut g, P, PRIEST, Zone::Battlefield);
    let shields = [0; 3].map(|_| put(&mut g, P, "Mirror Shield", Zone::Hand));
    g.state.players[P.index()].mana = [0; 6];
    branch(
        &mut g,
        Action::ActivateMana {
            card: id,
            ability: 0,
            production: [0, 0, 0, 0, 0, 2],
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    for (remaining, card) in [6, 4, 2].into_iter().zip(shields) {
        let funds = [0, 0, 0, 0, 0, remaining];
        assert_eq!(g.state.players[P.index()].mana, funds);
        let view = g.observe(P);
        assert_eq!(view.mana_lots.len(), 1);
        assert_eq!(view.mana_lots[0].amounts, funds);
        assert_eq!(
            view.mana_lots[0].restriction,
            mana_lots::ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
        );
        reject(&mut g, activate(priest));
        branch(&mut g, Action::AnnounceCast { card });
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(card));
    }
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.observe(P).mana_lots.is_empty());
}
