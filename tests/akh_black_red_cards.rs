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

fn declaration(game: &mut Game, attacker: CardId) {
    reach(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn choose_effect_object(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseEffectObject { object });
}

fn choose_additional_object(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn red_attack_exert_applies_the_printed_combat_effect() {
    for (name, base, exerted, keywords) in [
        ("Ahn-Crop Crasher", (3, 2), (3, 2), Keywords::HASTE),
        ("Emberhorn Minotaur", (4, 3), (5, 4), Keywords::MENACE),
        (
            "Glorybringer",
            (4, 4),
            (4, 4),
            Keywords::FLYING.union(Keywords::HASTE),
        ),
        ("Nef-Crop Entangler", (2, 1), (3, 3), Keywords::TRAMPLE),
    ] {
        let mut game = scenario(P);
        let attacker = put(&mut game, P, name, Zone::Battlefield);
        let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
        let own = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        assert_eq!(stats(&game, attacker), base);
        declaration(&mut game, attacker);
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseAttackExert { exert: false });
        assert!(decline.observe(P).exertions.is_none());
        act(&mut game, Action::ChooseAttackExert { exert: true });
        if name == "Glorybringer" {
            for invalid in [own, dragon] {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(invalid),
                    },
                );
            }
        }
        if matches!(name, "Ahn-Crop Crasher" | "Glorybringer") {
            select_target(&mut game, Target::Card(blocker));
        }
        settle(&mut game);
        assert_eq!(stats(&game, attacker), exerted);
        assert!(game.object_view(attacker).keywords.contains(keywords));
        assert_eq!(game.observe(P).exertions.unwrap().len(), 1);
        if name == "Glorybringer" {
            assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
            assert!(game.on_battlefield(dragon));
        }
        if name == "Ahn-Crop Crasher" {
            reach(&mut game, |game| game.state.pending == Pending::Blockers);
            reject(&mut game, Action::Block { blocker, attacker });
            act(
                &mut game,
                Action::Block {
                    blocker: dragon,
                    attacker,
                },
            );
        }
    }
}

#[test]
fn red_exert_observers_trigger_on_another_creature() {
    for name in ["Battlefield Scavenger", "Trueheart Twins"] {
        let mut game = scenario(P);
        let observer = put(&mut game, P, name, Zone::Battlefield);
        let attacker = put(&mut game, P, "Nef-Crop Entangler", Zone::Battlefield);
        let discard = put(&mut game, P, "Forest", Zone::Hand);
        let draw = put(&mut game, P, "Mountain", Zone::Library);
        let base = stats(&game, observer);
        declaration(&mut game, attacker);
        act(&mut game, Action::ChooseAttackExert { exert: true });
        reach(&mut game, |game| {
            !matches!(game.state.pending, Pending::Priority)
        });
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        if name == "Battlefield Scavenger" {
            reach(&mut game, |game| {
                game.legal_actions().contains(&Action::FinishEffectChoice)
            });
            let mut decline = game.clone();
            act(&mut decline, Action::FinishEffectChoice);
            assert_eq!(decline.object_view(discard).zone, Zone::Hand);
            choose_effect_object(&mut game, discard);
            if game.legal_actions().contains(&Action::FinishEffectChoice) {
                act(&mut game, Action::FinishEffectChoice);
            }
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
            assert_eq!(game.object_view(draw).zone, Zone::Hand);
        } else {
            if game.state.pending == Pending::Priority {
                settle(&mut game);
            }
            assert_eq!(stats(&game, observer), (base.0 + 1, base.1));
            assert_eq!(stats(&game, attacker), (4, 3));
        }
        let mut alone = scenario(P);
        let observer = put(&mut alone, P, name, Zone::Battlefield);
        declaration(&mut alone, observer);
        act(&mut alone, Action::ChooseAttackExert { exert: false });
        assert!(alone.observe(P).exertions.is_none());
    }
}

#[test]
fn bontu_uses_an_actual_creature_death_and_the_other_creature_cost() {
    let mut game = scenario(P);
    let bontu = put(&mut game, P, "Bontu the Glorified", Zone::Battlefield);
    let victim = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let top = put(&mut game, P, "Forest", Zone::Library);
    let before = (life(&game, P), life(&game, Q));
    let mut combat = game.clone();
    reach(&mut combat, |game| game.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: bontu });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: bontu,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let source = game.object_ref(bontu);
    reject(&mut game, Action::ChooseAdditionalCost { object: source });
    choose_additional_object(&mut game, victim);
    pay(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(
        (life(&game, P), life(&game, Q)),
        (before.0 + 1, before.1 - 1)
    );
    assert!(
        game.object_view(bontu)
            .keywords
            .contains(Keywords::MENACE.union(Keywords::INDESTRUCTIBLE))
    );
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: bontu });
}

#[test]
fn hazoret_threshold_and_discard_cost_use_the_current_hand() {
    let mut game = scenario(P);
    let hazoret = put(&mut game, P, "Hazoret the Fervent", Zone::Battlefield);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    let keep = put(&mut game, P, "Island", Zone::Hand);
    let mut combat = game.clone();
    reach(&mut combat, |game| game.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: hazoret });
    let before = life(&game, Q);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: hazoret,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    choose_additional_object(&mut game, discard);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(life(&game, Q), before - 2);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
    assert!(
        game.object_view(hazoret)
            .keywords
            .contains(Keywords::HASTE.union(Keywords::INDESTRUCTIBLE))
    );
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: hazoret });
}

#[test]
fn harsh_mentor_deals_damage_for_an_opponents_nonmana_permanent_activation() {
    let mut game = scenario(Q);
    put(&mut game, P, "Harsh Mentor", Zone::Battlefield);
    let mana = put(&mut game, Q, "Forest", Zone::Battlefield);
    let other = put(&mut game, Q, "Burning-Fist Minotaur", Zone::Battlefield);
    let fuel = put(&mut game, Q, "Mountain", Zone::Hand);
    let before = life(&game, Q);
    act(&mut game, Action::TapMana { card: mana });
    settle(&mut game);
    assert_eq!(life(&game, Q), before);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: other,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    choose_additional_object(&mut game, fuel);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(life(&game, Q), before - 2);
}

#[test]
fn hazorets_favor_only_sacrifices_the_accepted_combat_recipient() {
    let mut game = scenario(P);
    put(&mut game, P, "Hazoret's Favor", Zone::Battlefield);
    let chosen = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    reach(&mut game, |game| {
        game.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(chosen),
        })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    select_target(&mut game, Target::Card(chosen));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, chosen), (4, 2));
    assert!(game.object_view(chosen).keywords.contains(Keywords::HASTE));
    reach(&mut game, |game| !game.on_battlefield(chosen));
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    reach(&mut decline, |game| game.state.step == Step::End);
    assert!(decline.on_battlefield(chosen));
}
