//! Amonkhet black and red gameplay through the admitted definitions.
use crate::support::*;
use rustmage as _;
use rustmage::CardName;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn reach(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..96 {
        if done(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::ChooseEntryTimestamp { .. }
            )
        });
    }
    panic!(
        "state was not reached within 96 actions: {:?}",
        game.state.pending
    );
}

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

#[test]
fn combat_celebrant_untaps_the_other_attacker_and_cannot_exert_twice() {
    let mut game = scenario(P);
    let celebrant = put(&mut game, P, "Combat Celebrant", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let untap = put(&mut game, P, "Stony Strength", Zone::Hand);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    for card in [celebrant, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseAttackExert { exert: false });
    assert!(decline.object_view(other).tapped);
    act(&mut game, Action::ChooseAttackExert { exert: true });
    settle(&mut game);
    assert!(game.object_view(celebrant).tapped);
    assert!(!game.object_view(other).tapped);
    act(&mut game, Action::TapMana { card: forest });
    cast(&mut game, untap, Some(Target::Card(celebrant)));
    settle(&mut game);
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: celebrant });
    act(&mut game, Action::FinishAttackers);
    assert_ne!(game.state.pending, Pending::AttackExert { player: P });
    assert_eq!(game.observe(P).exertions.unwrap().len(), 1);
}

#[test]
fn cruel_reality_requires_a_sacrifice_then_uses_the_life_fallback() {
    let mut game = scenario(P);
    let curse = put(&mut game, P, "Cruel Reality", Zone::Hand);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, curse, Some(Target::Player(Q)));
    settle(&mut game);
    reach(&mut game, |game| {
        game.legal_actions()
            .iter()
            .any(|action| matches!(action, Action::Sacrifice { .. }))
    });
    assert_eq!(game.actor(), Some(Q));
    let land = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object: land });
    reject(&mut game, Action::DeclineEffectPayment);
    let object = game.object_ref(creature);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(life(&game, Q), 20);
    reach(&mut game, |game| life(game, Q) == 15);
    assert_eq!(life(&game, P), 20);
}

#[test]
fn dispossess_can_exile_more_than_four_from_the_named_artifact_cohort() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Dispossess", Zone::Hand);
    let targets: Vec<_> = [
        Zone::Library,
        Zone::Library,
        Zone::Hand,
        Zone::Hand,
        Zone::Graveyard,
    ]
    .into_iter()
    .map(|zone| put(&mut game, Q, "Gingerbrute", zone))
    .collect();
    let decoy = put(&mut game, Q, "Short Bow", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    pass_pair(&mut game);
    let name = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    };
    reject(&mut game, name("Forest"));
    assert!(game.legal_actions().contains(&name("Darksteel Citadel")));
    act(&mut game, name("Gingerbrute"));
    assert!(game.observe(Q).effect_choice.is_none());
    for &card in &targets {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    let object = game.object_ref(decoy);
    reject(&mut game, Action::SelectResolutionExile { object });
    act(&mut game, Action::FinishSearch);
    assert!(
        targets
            .iter()
            .all(|&card| game.object_view(card).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(decoy).zone, Zone::Hand);
}

#[test]
fn glorious_end_skips_the_current_turn_and_loses_at_the_casters_next_end_step() {
    let mut game = scenario(P);
    let original_turn = game.state.turn;
    let spell = put(&mut game, P, "Divination", Zone::Hand);
    let end = put(&mut game, Q, "Glorious End", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    cast(&mut game, end, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(end).zone, Zone::Exile);
    assert!(game.outcome().is_none());
    reach(&mut game, |game| game.outcome().is_some());
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
    assert_eq!(game.state.active, Q);
    assert_eq!(game.state.turn, original_turn + 1);
}

#[test]
fn lay_bare_reveals_but_cannot_discard_a_land_or_legendary_card() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Lay Bare the Heart", Zone::Hand);
    let legendary = put(&mut game, Q, "Nicol Bolas, God-Pharaoh", Zone::Hand);
    let land = put(&mut game, Q, "Darksteel Citadel", Zone::Hand);
    let valid = put(&mut game, Q, "Grizzly Bears", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(Q)));
    pass_pair(&mut game);
    let view = game.observe(P);
    for card in [legendary, land] {
        let object = game.object_ref(card);
        assert!(view.known_hand.contains(&object));
        reject(
            &mut game,
            Action::ChooseHandCard {
                object: Some(object),
            },
        );
    }
    let object = Some(game.object_ref(valid));
    act(&mut game, Action::ChooseHandCard { object });
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
}

#[test]
fn shadow_recovers_a_cycling_discard_and_excludes_an_unrelated_graveyard_card() {
    let mut game = scenario(P);
    let cycling = put(&mut game, P, "Desert Cerodon", Zone::Hand);
    let decoy = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    let shadow = put(&mut game, P, "Shadow of the Grave", Zone::Hand);
    activate(&mut game, cycling, 0, None);
    settle(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    cast(&mut game, shadow, None);
    settle(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Hand);
    assert_eq!(game.object_view(decoy).zone, Zone::Graveyard);
}

#[test]
fn soul_scar_replaces_shock_with_counters_even_when_the_placement_is_prohibited() {
    for prohibited in [false, true] {
        let mut game = scenario(P);
        let mage = put(&mut game, P, "Soul-Scar Mage", Zone::Hand);
        let victim = put(&mut game, Q, "Gigantosaurus", Zone::Battlefield);
        if prohibited {
            put(&mut game, Q, "Solemnity", Zone::Battlefield);
        }
        cast(&mut game, mage, None);
        settle(&mut game);
        let shock = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.stats(mage).power, 2);
        assert_eq!(game.stats(mage).toughness, 3);
        assert_eq!(game.object_view(victim).damage, 0);
        assert_eq!(
            game.counter_count(victim, CounterKind::MinusOne),
            if prohibited { 0 } else { 2 }
        );
    }
}

#[test]
fn trespassers_curse_drains_for_each_enchanted_players_creature() {
    let mut game = scenario(P);
    let curse = put(&mut game, P, "Trespasser's Curse", Zone::Hand);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let theirs = put(&mut game, Q, "Raise the Alarm", Zone::Hand);
    cast(&mut game, curse, Some(Target::Player(Q)));
    settle(&mut game);
    cast(&mut game, ours, None);
    settle(&mut game);
    assert_eq!(life(&game, P), 20);
    act(&mut game, Action::Pass);
    cast(&mut game, theirs, None);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!((life(&game, P), life(&game, Q)), (22, 18));
}

#[test]
fn insult_into_injury_doubles_both_recipients_and_exiles_the_split_card() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Insult // Injury", Zone::Hand);
    let victim = put(&mut game, Q, "Gigantosaurus", Zone::Battlefield);
    reject(&mut game, split(spell, SplitHalf::Right));
    act(&mut game, split(spell, SplitHalf::Left));
    pay(&mut game);
    settle(&mut game);
    assert!(game.observe(Q).damage_prevention_prohibited);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    reject(&mut game, split(spell, SplitHalf::Left));
    act(&mut game, split(spell, SplitHalf::Right));
    select_target(&mut game, Target::Card(victim));
    select_target(&mut game, Target::Player(Q));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 4);
    assert_eq!(life(&game, Q), 16);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn cut_and_ribbons_use_their_own_faces_and_ribbons_loses_x_life() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Cut // Ribbons", Zone::Hand);
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    act(&mut game, split(spell, SplitHalf::Left));
    select_target(&mut game, Target::Card(creature));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    act(&mut game, split(spell, SplitHalf::Right));
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(life(&game, Q), 17);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
}

#[test]
fn never_destroys_a_walker_and_return_exiles_a_graveyard_card_and_makes_a_zombie() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Never // Return", Zone::Hand);
    let walker = put(&mut game, Q, "Gideon, the Oathsworn", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    act(&mut game, split(spell, SplitHalf::Left));
    select_target(&mut game, Target::Card(walker));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    act(&mut game, split(spell, SplitHalf::Right));
    select_target(&mut game, Target::Card(walker));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Exile);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let zombie = game.controlled_token_ids(P).next().unwrap();
    assert!(game.object_view(zombie).has_subtype("Zombie"));
    assert_eq!(game.stats(zombie).power, 2);
    assert_eq!(game.stats(zombie).toughness, 2);
}
