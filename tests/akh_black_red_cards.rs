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

fn sacrifice(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::Sacrifice { object });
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
                game.legal_actions().contains(&Action::DeclineEffectPayment)
            });
            let mut decline = game.clone();
            act(&mut decline, Action::DeclineEffectPayment);
            assert_eq!(decline.object_view(discard).zone, Zone::Hand);
            act(&mut game, Action::Discard { card: discard });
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

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn verify_cycling_payment(game: &mut Game, card: CardId, generic: u32, colored: [u32; 6]) {
    let announce = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(game, announce);
    let costs = game.observe(game.actor().unwrap()).payment_request.unwrap();
    assert_eq!(costs.generic, generic);
    assert_eq!(costs.required, colored);
    pay(game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn red_black_discard_observers_trigger_once_for_each_actual_discard() {
    for (name, base, after_cycle, after_three) in [
        ("Archfiend of Ifnir", (5, 4), (5, 4), (5, 4)),
        ("Flameblade Adept", (1, 2), (2, 2), (4, 2)),
        ("Horror of the Broken Lands", (4, 4), (6, 5), (10, 7)),
        ("Pitiless Vizier", (4, 2), (4, 2), (4, 2)),
    ] {
        let mut game = scenario(P);
        let watcher = put(&mut game, P, name, Zone::Battlefield);
        let enemy = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
        let ally = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
        let cycle = put(&mut game, P, "Unburden", Zone::Hand);
        let draw = put(&mut game, P, "Forest", Zone::Library);
        assert_eq!(stats(&game, watcher), base);
        activate(&mut game, cycle, 0, None);
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, watcher), after_cycle);
        assert_eq!(game.object_view(draw).zone, Zone::Hand);
        let second = put(&mut game, P, "Mountain", Zone::Hand);
        let spell = put(&mut game, P, "Unburden", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(P)));
        pass_pair(&mut game);
        act(&mut game, Action::Discard { card: draw });
        act(&mut game, Action::Discard { card: second });
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, watcher), after_three);
        assert_eq!(stats(&game, ally), (6, 6));
        if name == "Archfiend of Ifnir" {
            assert_eq!(stats(&game, enemy), (3, 3));
            assert!(
                game.object_view(watcher)
                    .keywords
                    .contains(Keywords::FLYING)
            );
        }
        if name == "Pitiless Vizier" {
            assert!(
                game.object_view(watcher)
                    .keywords
                    .contains(Keywords::INDESTRUCTIBLE)
            );
        }
        reach(&mut game, |game| game.state.active == Q);
        assert_eq!(stats(&game, watcher), base);
        assert!(
            !game
                .object_view(watcher)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
    for (name, generic, mana) in [
        ("Archfiend of Ifnir", 2, [0; 6]),
        ("Horror of the Broken Lands", 0, [0, 0, 1, 0, 0, 0]),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let opposing = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        verify_cycling_payment(&mut game, card, generic, mana);
        settle(&mut game);
        assert_eq!(stats(&game, opposing), (2, 2));
    }
}

#[test]
fn faith_and_sniper_use_independent_payments_after_their_trigger_choices() {
    for name in ["Faith of the Devoted", "Ruthless Sniper"] {
        let mut game = scenario(P);
        put(&mut game, P, name, Zone::Battlefield);
        let target = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let cycle = put(&mut game, P, "Desert Cerodon", Zone::Hand);
        let before = (life(&game, P), life(&game, Q));
        activate(&mut game, cycle, 0, None);
        if name == "Ruthless Sniper" {
            select_target(&mut game, Target::Card(target));
        }
        pass_pair(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!((life(&decline, P), life(&decline, Q)), before);
        assert_eq!(stats(&decline, target), (2, 2));
        assert_eq!(game.observe(P).resolution_payment.unwrap().cost.generic, 1);
        act(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        settle(&mut game);
        if name == "Faith of the Devoted" {
            assert_eq!(
                (life(&game, P), life(&game, Q)),
                (before.0 + 2, before.1 - 2)
            );
        } else {
            assert_eq!(stats(&game, target), (1, 1));
        }
    }
}

#[test]
fn black_entry_counters_target_your_creatures_and_report_actual_placement() {
    for (name, amount) in [("Baleful Ammit", 1), ("Plague Belcher", 2)] {
        for prohibited in [false, true] {
            let mut game = scenario(P);
            put(&mut game, P, "Nest of Scarabs", Zone::Battlefield);
            if prohibited {
                put(&mut game, Q, "Solemnity", Zone::Battlefield);
            }
            let body = put(&mut game, P, name, Zone::Hand);
            let zombie = spawn(
                &mut game,
                P,
                Card::from_catalogue_id(5258),
                Zone::Battlefield,
            );
            let zombie_ref = game.object_ref(zombie);
            let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
            let before = life(&game, Q);
            cast(&mut game, body, None);
            pass_pair(&mut game);
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            assert!(game.legal_actions().contains(&Action::ChooseTarget {
                target: Target::Card(body)
            }));
            select_target(&mut game, Target::Card(zombie));
            pass_pair(&mut game);
            order_triggers(&mut game);
            settle(&mut game);
            let insects: Vec<_> = game
                .controlled_token_ids(P)
                .filter(|&token| game.object_view(token).has_subtype("Insect"))
                .collect();
            assert_eq!(insects.len(), if prohibited { 0 } else { amount });
            for insect in insects {
                assert_eq!(stats(&game, insect), (1, 1));
            }
            let zombie_died = name == "Plague Belcher" && !prohibited;
            assert_eq!(life(&game, Q), before - i128::from(zombie_died));
            let same_zombie_remains =
                game.on_battlefield(zombie) && game.object_ref(zombie) == zombie_ref;
            assert_eq!(same_zombie_remains, !zombie_died);
            if same_zombie_remains {
                assert_eq!(
                    game.counter_count(zombie, CounterKind::MinusOne),
                    u64::from(!prohibited)
                );
            }
            if name == "Baleful Ammit" {
                assert!(game.object_view(body).keywords.contains(Keywords::LIFELINK));
            } else {
                assert!(game.object_view(body).keywords.contains(Keywords::MENACE));
            }
        }
    }
}

#[test]
fn bloodrage_brawler_discards_while_grim_strider_recalculates() {
    let mut game = scenario(P);
    let strider = put(&mut game, P, "Grim Strider", Zone::Battlefield);
    let brawler = put(&mut game, P, "Bloodrage Brawler", Zone::Hand);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    assert_eq!(stats(&game, strider), (4, 4));
    cast(&mut game, brawler, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, strider), (5, 5));
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(stats(&game, brawler), (4, 3));
    assert_eq!(stats(&game, strider), (6, 6));
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn deem_and_stir_cycling_triggers_resolve_before_the_cycling_draw() {
    for (name, color) in [
        ("Deem Worthy", [0, 0, 0, 1, 0, 0]),
        ("Stir the Sands", [0, 0, 1, 0, 0, 0]),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let draw = put(&mut game, P, "Mountain", Zone::Library);
        let mut normal = game.clone();
        cast(
            &mut normal,
            card,
            (name == "Deem Worthy").then_some(Target::Card(victim)),
        );
        settle(&mut normal);
        if name == "Deem Worthy" {
            assert_eq!(normal.object_view(victim).zone, Zone::Graveyard);
        } else {
            assert_eq!(normal.controlled_token_ids(P).count(), 3);
        }
        verify_cycling_payment(&mut game, card, 3, color);
        if name == "Deem Worthy" {
            select_target(&mut game, Target::Card(victim));
        }
        pass_pair(&mut game);
        assert_eq!(game.object_view(draw).zone, Zone::Library);
        if name == "Deem Worthy" {
            let mut decline = game.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert!(decline.on_battlefield(victim));
            act(&mut game, Action::ChooseOptional { accept: true });
            assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
        } else {
            let token = game.controlled_token_ids(P).next().unwrap();
            assert!(game.object_view(token).has_subtype("Zombie"));
            assert_eq!(stats(&game, token), (2, 2));
        }
        settle(&mut game);
        assert_eq!(game.object_view(draw).zone, Zone::Hand);
    }
}

#[test]
fn sweltering_suns_sweeps_both_creature_cohorts_and_can_cycle() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Sweltering Suns", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let draw = put(&mut game, P, "Mountain", Zone::Library);
    let mut cycle = game.clone();
    verify_cycling_payment(&mut cycle, card, 3, [0; 6]);
    settle(&mut cycle);
    assert_eq!(cycle.object_view(draw).zone, Zone::Hand);
    assert!(cycle.on_battlefield(ally));
    cast(&mut game, card, None);
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert!(game.on_battlefield(land));
}

#[test]
fn naga_requires_your_liliana_and_targets_an_opponent() {
    let mut game = scenario(P);
    let naga = put(&mut game, P, "Desiccated Naga", Zone::Battlefield);
    let route = Action::AnnounceActivate {
        card: naga,
        ability: 0,
        counter_payment: Counters::default(),
    };
    put(
        &mut game,
        Q,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    reject(&mut game, route.clone());
    let liliana = put(
        &mut game,
        P,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.state.objects[liliana as usize].counters.loyalty = 6;
    let before = (life(&game, P), life(&game, Q));
    act(&mut game, route);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    select_target(&mut game, Target::Player(Q));
    pay(&mut game);
    game.move_object(liliana, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(
        (life(&game, P), life(&game, Q)),
        (before.0 + 2, before.1 - 2)
    );
}

#[test]
fn dread_wanderer_returns_tapped_only_at_the_live_hand_threshold() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Dread Wanderer", Zone::Hand);
    cast(&mut game, card, None);
    settle(&mut game);
    assert!(game.object_view(card).tapped);
    game.move_object(card, Zone::Graveyard);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    put(&mut game, P, "Island", Zone::Hand);
    let route = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, route.clone());
    game.move_object(discard, Zone::Graveyard);
    act(&mut game, route);
    pay(&mut game);
    put(&mut game, P, "Swamp", Zone::Hand);
    settle(&mut game);
    assert!(game.on_battlefield(card));
    assert!(game.object_view(card).tapped);
}

#[test]
fn manticore_chooses_sacrifice_before_target_and_embalms_the_exact_card() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Heart-Piercer Manticore", Zone::Hand);
    let fuel = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[fuel as usize].growth.power = 2;
    let before = life(&game, Q);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(decline.on_battlefield(fuel));
    sacrifice(&mut game, fuel);
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    select_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(life(&game, Q), before - 4);
    game.move_object(source, Zone::Graveyard);
    activate(&mut game, source, 0, None);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    let token = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(stats(&game, token), (4, 3));
    assert_eq!(game.object_mana_value(token), 0);
    assert!(game.object_view(token).has_subtype("Zombie"));
    assert!(game.object_view(token).has_subtype("Manticore"));
}

#[test]
fn javelineer_restricts_blocking_even_with_solemnity() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Merciless Javelineer", Zone::Battlefield);
    let fuel = put(&mut game, P, "Forest", Zone::Hand);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Solemnity", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    select_target(&mut game, Target::Card(victim));
    choose_additional_object(&mut game, fuel);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, victim), (2, 2));
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    declaration(&mut game, attacker);
    reach(&mut game, |game| game.state.pending == Pending::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: victim,
            attacker,
        },
    );
}

#[test]
fn neheb_grants_minotaur_first_strike_and_discard_after_player_damage() {
    let mut game = scenario(P);
    let neheb = put(&mut game, P, "Neheb, the Worthy", Zone::Battlefield);
    let ally = put(&mut game, P, "Glint-Horn Buccaneer", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Glint-Horn Buccaneer", Zone::Battlefield);
    let first = put(&mut game, P, "Forest", Zone::Hand);
    let own = put(&mut game, P, "Island", Zone::Hand);
    let opposing = put(&mut game, Q, "Mountain", Zone::Hand);
    let before = life(&game, Q);
    assert_eq!(stats(&game, neheb), (2, 2));
    assert_eq!(stats(&game, ally), (2, 4));
    assert!(
        game.object_view(ally)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    game.move_object(first, Zone::Graveyard);
    assert_eq!(stats(&game, neheb), (4, 2));
    assert_eq!(stats(&game, ally), (4, 4));
    declaration(&mut game, neheb);
    reach(&mut game, |game| {
        game.legal_actions()
            .iter()
            .any(|action| matches!(action, Action::Discard { .. }))
    });
    assert_eq!(life(&game, Q), before - 4);
    assert_eq!(game.actor(), Some(P));
    act(&mut game, Action::Discard { card: own });
    assert_eq!(game.actor(), Some(Q));
    act(&mut game, Action::Discard { card: opposing });
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
}

#[test]
fn warfire_counts_only_your_live_instant_and_sorcery_cards() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Warfire Javelineer", Zone::Hand);
    let foe = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    put(&mut game, Q, "Unburden", Zone::Graveyard);
    put(&mut game, P, "Shock", Zone::Graveyard);
    put(&mut game, P, "Cut // Ribbons", Zone::Graveyard);
    put(&mut game, P, "Forest", Zone::Graveyard);
    let late = put(&mut game, P, "Unburden", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    select_target(&mut game, Target::Card(foe));
    let mut branch = game.clone();
    settle(&mut branch);
    assert!(branch.on_battlefield(foe));
    assert_eq!(branch.state.objects[foe as usize].damage, 2);
    game.move_object(late, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
}

#[test]
fn by_force_chooses_exactly_x_distinct_artifacts_including_zero() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "By Force", Zone::Hand);
    let first = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let second = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let nonartifact = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let mut zero = game.clone();
    act(&mut zero, Action::AnnounceCast { card: spell });
    act(&mut zero, Action::ChooseX { value: 0 });
    if zero.legal_actions().contains(&Action::FinishTargets) {
        act(&mut zero, Action::FinishTargets);
    }
    pay(&mut zero);
    settle(&mut zero);
    assert!(zero.on_battlefield(first));
    assert!(zero.on_battlefield(second));

    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(nonartifact),
        },
    );
    select_target(&mut game, Target::Card(first));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    select_target(&mut game, Target::Card(second));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert!(game.on_battlefield(nonartifact));
}

#[test]
fn consuming_fervor_grants_the_bearers_upkeep_trigger() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Consuming Fervor", Zone::Hand);
    let bearer = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (5, 5));
    game.begin_step(Step::Upkeep);
    assert!(game.state.stack.is_empty() && game.state.pending_triggers.is_empty());
    game.state.active = Q;
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut detached = game.clone();
    game.move_object(aura, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (1, 1));
    settle(&mut detached);
    assert_eq!(stats(&detached, bearer), (4, 4));
    assert_eq!(detached.object_view(bearer).counters.minus_one, 1);
}

#[test]
fn lilianas_influence_searches_for_the_exact_name_even_when_counters_are_prevented() {
    for prohibited in [false, true] {
        let mut game = scenario(P);
        let spell = put(&mut game, P, "Liliana's Influence", Zone::Hand);
        let right = put(&mut game, P, "Liliana, Death Wielder", Zone::Graveyard);
        let wrong = put(&mut game, P, "Liliana, Death's Majesty", Zone::Graveyard);
        let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        if prohibited {
            put(&mut game, Q, "Solemnity", Zone::Battlefield);
        }
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(stats(&game, ally), (2, 2));
        assert_eq!(
            stats(&game, enemy),
            if prohibited { (2, 2) } else { (1, 1) }
        );
        act(
            &mut game,
            Action::ChooseSearchZones {
                library: false,
                graveyard: true,
            },
        );
        reject(&mut game, Action::ChooseSearch { card: wrong });
        act(&mut game, Action::ChooseSearch { card: right });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(right).zone, Zone::Hand);
        assert_eq!(game.object_view(wrong).zone, Zone::Graveyard);
    }
}

#[test]
fn zombie_anthems_track_current_subtypes_and_the_lord_grants_menace_to_both_sides() {
    let mut game = scenario(P);
    let lord = put(&mut game, P, "Lord of the Accursed", Zone::Battlefield);
    let mastery = put(&mut game, P, "Liliana's Mastery", Zone::Hand);
    let allied = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let ordinary = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, lord), (2, 3));
    assert_eq!(stats(&game, allied), (3, 3));
    cast(&mut game, mastery, None);
    settle(&mut game);
    assert_eq!(stats(&game, lord), (3, 4));
    assert_eq!(stats(&game, allied), (4, 4));
    assert_eq!(stats(&game, ordinary), (2, 2));
    assert_eq!(stats(&game, enemy), (2, 2));
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(stats(&game, token), (4, 4));
    }
    game.state.objects[lord as usize].summoning_sick = true;
    let grant = Action::AnnounceActivate {
        card: lord,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, grant.clone());
    game.state.objects[lord as usize].summoning_sick = false;
    act(&mut game, grant);
    let payment = game.observe(P).payment_request.unwrap();
    assert_eq!(payment.generic, 1);
    assert_eq!(payment.required, [0, 0, 1, 0, 0, 0]);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(lord).tapped);
    for zombie in [lord, allied, enemy] {
        assert!(game.object_view(zombie).keywords.contains(Keywords::MENACE));
    }
    assert!(
        !game
            .object_view(ordinary)
            .keywords
            .contains(Keywords::MENACE)
    );
    let late = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    assert!(!game.object_view(late).keywords.contains(Keywords::MENACE));
    game.move_object(mastery, Zone::Graveyard);
    assert_eq!(stats(&game, allied), (3, 3));
}

#[test]
fn death_wielder_offers_zero_targets_and_reanimates_only_own_creatures() {
    let mut game = scenario(P);
    let walker = put(&mut game, P, "Liliana, Death Wielder", Zone::Hand);
    let fresh = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let marked = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[marked as usize].counters.minus_one = 1;
    let first = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut game, P, "Walking Corpse", Zone::Graveyard);
    let opponent = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).counters.loyalty, 5);
    let mut add = game.clone();
    activate(&mut add, walker, 0, None);
    settle(&mut add);
    assert_eq!(add.object_view(walker).counters.loyalty, 7);
    assert_eq!(stats(&add, fresh), (2, 2));
    let mut choose_mark = game.clone();
    activate(&mut choose_mark, walker, 0, Some(Target::Card(fresh)));
    settle(&mut choose_mark);
    assert_eq!(stats(&choose_mark, fresh), (1, 1));
    let mut destroy = game.clone();
    act(
        &mut destroy,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut destroy,
        Action::ChooseTarget {
            target: Target::Card(fresh),
        },
    );
    select_target(&mut destroy, Target::Card(marked));
    if matches!(destroy.state.pending, Pending::PayCosts { .. }) {
        pay(&mut destroy);
    }
    settle(&mut destroy);
    assert_eq!(destroy.object_view(walker).counters.loyalty, 2);
    assert_eq!(destroy.object_view(marked).zone, Zone::Graveyard);
    game.state.objects[walker as usize].counters.loyalty = 11;
    activate(&mut game, walker, 2, None);
    reach(&mut game, |game| {
        game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
    });
    assert_eq!(game.object_view(walker).counters.loyalty, 1);
    for creature in [first, second] {
        assert!(game.on_battlefield(creature));
    }
    for card in [opponent, land] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn deaths_majesty_mills_and_adds_zombie_characteristics_before_destroying_non_zombies() {
    let mut game = scenario(P);
    let walker = put(&mut game, P, "Liliana, Death's Majesty", Zone::Hand);
    let returned = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let ordinary = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let zombie = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let mills = [
        put(&mut game, P, "Forest", Zone::Library),
        put(&mut game, P, "Mountain", Zone::Library),
    ];
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).counters.loyalty, 5);
    let mut plus = game.clone();
    activate(&mut plus, walker, 0, None);
    settle(&mut plus);
    assert_eq!(plus.object_view(walker).counters.loyalty, 6);
    assert_eq!(plus.controlled_token_ids(P).count(), 1);
    for card in mills {
        assert_eq!(plus.object_view(card).zone, Zone::Graveyard);
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    select_target(&mut game, Target::Card(returned));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    let revived = game.object_view(returned);
    assert_eq!(revived.zone, Zone::Battlefield);
    assert!(revived.has_subtype("Bear"));
    assert!(revived.has_subtype("Zombie"));
    assert_eq!(
        revived.colors,
        (1 << ChoiceColor::Green.index()) | (1 << ChoiceColor::Black.index())
    );
    reach(&mut game, |game| {
        game.state.active == P && game.state.turn > 3 && game.state.step == Step::Main1
    });
    game.state.objects[walker as usize].counters.loyalty = 8;
    activate(&mut game, walker, 2, None);
    settle(&mut game);
    assert!(game.on_battlefield(returned));
    assert!(game.on_battlefield(zombie));
    assert_eq!(game.object_view(ordinary).zone, Zone::Graveyard);
}

#[test]
fn limits_of_solidarity_returns_control_at_cleanup_and_can_cycle() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Limits of Solidarity", Zone::Hand);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[creature as usize].tapped = true;
    let draw = put(&mut game, P, "Mountain", Zone::Library);
    let mut cycle = game.clone();
    verify_cycling_payment(&mut cycle, spell, 2, [0; 6]);
    settle(&mut cycle);
    assert_eq!(cycle.object_view(draw).zone, Zone::Hand);
    assert_eq!(cycle.object_view(creature).controller, Q);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, P);
    assert!(!game.object_view(creature).tapped);
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::HASTE)
    );
    declaration(&mut game, creature);
    reach(&mut game, |game| game.state.active == Q);
    assert_eq!(game.object_view(creature).controller, Q);
    assert!(
        !game
            .object_view(creature)
            .keywords
            .contains(Keywords::HASTE)
    );
}

#[test]
fn red_and_black_trials_use_their_own_etb_then_return_for_a_cartouche() {
    for name in ["Trial of Ambition", "Trial of Zeal"] {
        let mut game = scenario(P);
        let trial = put(&mut game, P, name, Zone::Hand);
        let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let foe = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let cartouche = put(&mut game, P, "Cartouche of Knowledge", Zone::Hand);
        let normal_aura = put(&mut game, P, "Valor of the Worthy", Zone::Hand);
        let before = life(&game, Q);
        cast(&mut game, trial, None);
        pass_pair(&mut game);
        if name == "Trial of Ambition" {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(P),
                },
            );
        }
        select_target(&mut game, Target::Player(Q));
        pass_pair(&mut game);
        if name == "Trial of Ambition" {
            assert_eq!(game.actor(), Some(Q));
            sacrifice(&mut game, foe);
            assert_eq!(game.object_view(foe).zone, Zone::Graveyard);
            assert_eq!(life(&game, Q), before);
        } else {
            assert_eq!(life(&game, Q), before - 3);
        }
        cast(&mut game, normal_aura, Some(Target::Card(own)));
        settle(&mut game);
        assert!(game.on_battlefield(trial));
        cast(&mut game, cartouche, Some(Target::Card(own)));
        pass_pair(&mut game);
        order_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(trial).zone, Zone::Hand);
    }
}

#[test]
fn canonical_black_red_cycling_cards_pay_their_printed_prices() {
    for (name, generic, cost) in [
        ("Pursue Glory", 2, [0; 6]),
        ("Scarab Feast", 0, [0, 0, 1, 0, 0, 0]),
        ("Unburden", 2, [0; 6]),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let draw = put(&mut game, P, "Mountain", Zone::Library);
        verify_cycling_payment(&mut game, card, generic, cost);
        settle(&mut game);
        assert_eq!(game.object_view(draw).zone, Zone::Hand);
    }
}

#[test]
fn canonical_bone_picker_and_khenra_play_their_printed_morbid_and_prowess() {
    let mut game = scenario(P);
    let picker = put(&mut game, P, "Bone Picker", Zone::Hand);
    let khenra = put(&mut game, P, "Nimble-Blade Khenra", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: picker };
    let mut baseline = game.clone();
    act(&mut baseline, announce.clone());
    assert_eq!(baseline.observe(P).payment_request.unwrap().generic, 3);
    cast(&mut game, shock, Some(Target::Card(creature)));
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, khenra), (2, 4));
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    act(&mut game, announce);
    assert_eq!(game.observe(P).payment_request.unwrap().generic, 0);
    assert_eq!(
        game.observe(P).payment_request.unwrap().required,
        [0, 0, 1, 0, 0, 0]
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, khenra), (2, 4));
    assert!(
        game.object_view(picker)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
    );
    reach(&mut game, |game| game.state.active == Q);
    assert_eq!(stats(&game, khenra), (1, 3));
}
