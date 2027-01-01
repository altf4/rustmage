//! M15 permanents, their shared abilities and generated objects through actual play.
use crate::support::*;
use rustmage_core::{CardName, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn order(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

fn target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn start(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16, aim: Option<Target>) {
    act(g, start(card, ability));
    if let Some(aim) = aim {
        target(g, aim);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

fn cast_permanent(g: &mut Game, name: &str) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, None);
    settle(g);
    assert!(g.on_battlefield(id));
    id
}

fn cleanup(g: &mut Game) {
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
}

fn attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}

fn blockers(g: &mut Game, card: CardId) {
    attackers(g);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
    resolve(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

fn strip(g: &mut Game, id: CardId, source: CardId) {
    g.remove_abilities_exact(
        &[g.object_ref(id)],
        g.object_ref(source),
        Q,
        AnimationDuration::EndOfTurn,
    );
}

#[test]
fn constricting_exiles_end_with_each_entrant_even_after_the_provider_leaves() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let grantor = put(&mut g, P, "Constricting Sliver", Zone::Hand);
    let recipient = put(&mut g, P, "Diffusion Sliver", Zone::Hand);
    for (card, victim) in [(grantor, bear), (recipient, giant)] {
        cast(&mut g, card, None);
        resolve(&mut g);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(grantor),
            },
        );
        target(&mut g, Target::Card(victim));
        assert_eq!(
            g.state.stack.last().unwrap().source.unwrap().object,
            g.object_ref(card)
        );
        let mut gone = g.clone();
        gone.move_object(card, Zone::Exile);
        settle(&mut gone);
        assert!(gone.on_battlefield(victim));
        resolve(&mut g);
        let mut no = g.clone();
        act(&mut no, Action::ChooseOptional { accept: false });
        settle(&mut no);
        assert!(no.on_battlefield(victim));
        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Exile);
    }
    for (card, victim) in [(grantor, bear), (recipient, giant)] {
        let kill = put(&mut g, P, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(card)));
        assert_eq!(g.state.stack.len(), 1, "friendly targeting is free");
        settle(&mut g);
        assert!(g.on_battlefield(victim));
        assert_eq!(g.object_view(victim).controller, Q);
        assert_eq!(g.on_battlefield(giant), card == recipient);
    }
}

#[test]
fn diffusion_taxes_opposing_spells_and_abilities_for_each_sliver_target() {
    let mut g = scenario(Q);
    let source = put(&mut g, P, "Diffusion Sliver", Zone::Battlefield);
    let recipient = put(&mut g, P, "Venom Sliver", Zone::Battlefield);
    let armory = put(&mut g, Q, "Sacred Armory", Zone::Battlefield);
    activate(&mut g, armory, 0, Some(Target::Card(recipient)));
    assert_eq!(g.state.stack.len(), 2);
    resolve(&mut g);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(stats(&g, recipient), (1, 1));
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(source)));
    resolve(&mut g);
    assert_eq!(g.actor(), Some(Q));
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn sliver_grants_follow_control_and_are_lost_independently_during_combat() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, "Sliver Hivelord", Zone::Battlefield);
    let red = put(&mut g, P, "Belligerent Sliver", Zone::Battlefield);
    let green = put(&mut g, P, "Venom Sliver", Zone::Battlefield);
    let all = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Leeching Sliver", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for keyword in [
        Keywords::MENACE,
        Keywords::DEATHTOUCH,
        Keywords::INDESTRUCTIBLE,
    ] {
        for id in [lord, red, green, all] {
            assert!(g.keywords(id).contains(keyword));
        }
        for id in [enemy, bear] {
            assert!(!g.keywords(id).contains(keyword));
        }
    }
    let mut combat = g.clone();
    blockers(&mut combat, green);
    act(
        &mut combat,
        Action::Block {
            blocker: enemy,
            attacker: green,
        },
    );
    reject(&mut combat, Action::FinishBlockers);
    act(
        &mut combat,
        Action::Block {
            blocker: other,
            attacker: green,
        },
    );
    act(&mut combat, Action::FinishBlockers);

    g.change_controller(g.object_ref(green), Q);
    assert!(!g.keywords(all).contains(Keywords::DEATHTOUCH));
    assert!(g.keywords(enemy).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(green).contains(Keywords::INDESTRUCTIBLE));
    strip(&mut g, red, other);
    assert!(!g.keywords(all).contains(Keywords::MENACE));
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(all)));
    settle(&mut g);
    assert!(g.on_battlefield(all));
    assert_eq!(g.object_view(all).damage, 2);
    strip(&mut g, lord, other);
    g.state_based_actions();
    assert_eq!(g.object_view(all).zone, Zone::Graveyard);
}

#[test]
fn leeching_counts_its_own_attack_and_other_slivers_attacking_a_walker() {
    let mut g = scenario(P);
    let black = put(&mut g, P, "Leeching Sliver", Zone::Battlefield);
    let red = put(&mut g, P, "Belligerent Sliver", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, Q, "Garruk, Apex Predator", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let defender = g.object_ref(walker);
    attackers(&mut g);
    act(&mut g, Action::Attack { card: black });
    act(&mut g, Action::Attack { card: bear });
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: red,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
}

#[test]
fn hive_restricts_colored_mana_to_sliver_spells_and_checks_a_token_witness_only_once() {
    let mut g = scenario(P);
    let hive = put(&mut g, P, "Sliver Hive", Zone::Battlefield);
    let sliver = put(&mut g, P, "Venom Sliver", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    let armory = put(&mut g, P, "Sacred Armory", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Venom Sliver", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    let mut colorless = g.clone();
    choose(&mut colorless, |action| {
        matches!(action,
        Action::TapMana { card } | Action::ActivateMana { card, ability: 0, .. } if *card == hive)
    });
    assert_eq!(colorless.state.players[P.index()].mana[5], 2);
    activate(&mut colorless, armory, 0, Some(Target::Card(opposing)));
    settle(&mut colorless);
    assert_eq!(stats(&colorless, opposing), (2, 1));
    reject(&mut g, Action::AnnounceCast { card: bear });
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: sliver })
    );
    for i in 0..5 {
        let mut unit = [0; 6];
        unit[i] = 1;
        let mut trial = g.clone();
        act(&mut trial, mana(hive, 1, unit));
        assert!(trial.object_view(hive).tapped);
        reject(&mut trial, start(armory, 0));
        reject(&mut trial, Action::AnnounceCast { card: bear });
        if i == 4 {
            cast(&mut trial, sliver, None);
            settle(&mut trial);
            assert!(trial.on_battlefield(sliver));
        }
    }
    g.state.players[P.index()].mana[5] = 5;
    reject(&mut g, start(hive, 2));
    let witness = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    g.state.players[P.index()].mana[5] = 4;
    reject(&mut g, start(hive, 2));
    g.state.players[P.index()].mana[5] = 5;
    activate(&mut g, hive, 2, None);
    assert!(g.object_view(hive).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    g.move_object(witness, Zone::Exile);
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert!(g.has_subtype(token, "Sliver"));
    assert_eq!(g.object_view(token).colors, 0);
    assert_eq!(stats(&g, token), (1, 1));
}

fn convoke(g: &mut Game, spell: CardId, donors: &[CardId]) {
    act(g, Action::AnnounceCast { card: spell });
    act(g, Action::BeginConvoke);
    for &id in donors {
        let object = g.object_ref(id);
        act(
            g,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Generic,
            },
        );
    }
    pay(g);
    assert!(donors.iter().all(|&id| g.object_view(id).tapped));
}

#[test]
fn chief_engineer_helps_cast_only_the_controllers_artifacts_and_can_contribute_itself() {
    let mut g = scenario(P);
    put(&mut g, Q, "Chief Engineer", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let clock = put(&mut g, P, "Grindclock", Zone::Hand);
    let spell = put(&mut g, P, "Bear Cub", Zone::Hand);
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: clock });
    let engineer = put(&mut g, P, "Chief Engineer", Zone::Battlefield);
    g.state.objects[engineer as usize].summoning_sick = true;
    reject(&mut g, Action::AnnounceCast { card: spell });
    convoke(&mut g, clock, &[engineer, bear]);
    settle(&mut g);
    assert!(g.on_battlefield(clock));
    assert!(!g.object_view(giant).tapped);
}

#[test]
fn obelisk_convokes_then_applies_the_entry_choice_to_the_current_controllers_creatures() {
    let mut g = scenario(P);
    let obelisk = put(&mut g, P, "Obelisk of Urd", Zone::Hand);
    let donor = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Venom Sliver", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    convoke(&mut g, obelisk, &[donor, bear]);
    resolve(&mut g);
    let value = EntryChoiceValue::CreatureType(CreatureType::printed("Sliver"));
    let choice = Action::ChooseEntryValue { value };
    let index = g.legal_actions().iter().position(|a| *a == choice).unwrap();
    let before = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut g, choice);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    settle(&mut g);
    assert_eq!(g.object_view(obelisk).entry_choice, Some(value));
    let late = put(&mut g, P, "Venom Sliver", Zone::Battlefield);
    assert_eq!(stats(&g, donor), (3, 3));
    assert_eq!(stats(&g, late), (3, 3));
    assert_eq!(stats(&g, enemy), (1, 1));
    assert_eq!(stats(&g, bear), (2, 2));
    g.change_controller(g.object_ref(obelisk), Q);
    assert_eq!(stats(&g, late), (1, 1));
    assert_eq!(stats(&g, enemy), (3, 3));
}

fn revoker(g: &mut Game, chosen: &str) -> CardId {
    let id = put(g, P, "Phyrexian Revoker", Zone::Hand);
    cast(g, id, None);
    resolve(g);
    let name = |n| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(n).unwrap()),
    };
    reject(g, name("Sliver Hive"));
    act(g, name(chosen));
    settle(g);
    id
}

#[test]
fn revoker_denies_both_players_mana_and_the_servant_can_split_haste_once_unlocked() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Generator Servant", Zone::Battlefield);
    let other = put(&mut g, Q, "Generator Servant", Zone::Battlefield);
    let lock = revoker(&mut g, "Generator Servant");
    let generate = |id| mana(id, 0, [0, 0, 0, 0, 0, 2]);
    reject(&mut g, generate(own));
    let mut branch = g.clone();
    act(&mut branch, Action::Pass);
    reject(&mut branch, generate(other));
    strip(&mut g, lock, other);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 2, 0];
    act(&mut g, generate(own));
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana[5], 2);
    let mut artifact = g.clone();
    let clock = put(&mut artifact, P, "Grindclock", Zone::Hand);
    act(&mut artifact, Action::AnnounceCast { card: clock });
    act(
        &mut artifact,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    settle(&mut artifact);
    assert!(!artifact.keywords(clock).contains(Keywords::HASTE));
    let creatures = [(); 2].map(|_| put(&mut g, P, "Venom Sliver", Zone::Hand));
    for card in creatures {
        act(&mut g, Action::AnnounceCast { card });
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, 1],
            },
        );
        settle(&mut g);
        assert!(g.keywords(card).contains(Keywords::HASTE));
        assert!(g.can_declare_attacker(P, card));
    }
    cleanup(&mut g);
    for id in creatures {
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}

#[test]
fn each_staff_watches_its_own_color_and_basic_type_for_its_controller_alone() {
    let staffs = [
        ("Staff of the Death Magus", "Swamp", "Accursed Spirit"),
        ("Staff of the Flame Magus", "Mountain", "Hill Giant"),
        ("Staff of the Mind Magus", "Island", "Chief Engineer"),
        ("Staff of the Sun Magus", "Plains", "Serra Angel"),
        ("Staff of the Wild Magus", "Forest", "Bear Cub"),
    ];
    for (index, (staff, land, spell)) in staffs.into_iter().enumerate() {
        let mut g = scenario(P);
        put(&mut g, P, staff, Zone::Battlefield);
        put(&mut g, Q, staff, Zone::Battlefield);
        let mut wrong = g.clone();
        let (_, off_land, off_spell) = staffs[(index + 1) % staffs.len()];
        let card = put(&mut wrong, P, off_land, Zone::Hand);
        act(&mut wrong, Action::PlayLand { card });
        settle(&mut wrong);
        cast_permanent(&mut wrong, off_spell);
        assert_eq!(wrong.state.players[P.index()].life, 20, "{staff}");
        let card = put(&mut g, P, land, Zone::Hand);
        act(&mut g, Action::PlayLand { card });
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].life, 21, "{staff}");
        let creature = put(&mut g, P, spell, Zone::Hand);
        cast(&mut g, creature, None);
        assert_eq!(g.state.stack.len(), 2, "{staff}");
        resolve(&mut g);
        assert_eq!(g.state.players[P.index()].life, 22, "{staff}");
        assert_eq!(g.object_view(creature).zone, Zone::Stack);
        settle(&mut g);
        assert_eq!(g.state.players[Q.index()].life, 20, "{staff}");
    }
}

#[test]
fn urborg_and_stormtide_add_both_types_before_entry_without_retriggering_old_lands() {
    let mut g = scenario(P);
    put(&mut g, P, "Staff of the Death Magus", Zone::Battlefield);
    put(&mut g, P, "Staff of the Mind Magus", Zone::Battlefield);
    // The first basic type in WUBRG order uses TapMana. Keep that slot
    // white as the two additional mana abilities appear and disappear.
    let old = put(&mut g, P, "Plains", Zone::Battlefield);
    let other = put(&mut g, Q, "Mountain", Zone::Battlefield);
    let leviathan = put(&mut g, Q, "Stormtide Leviathan", Zone::Battlefield);
    let land = put(&mut g, P, "Urborg, Tomb of Yawgmoth", Zone::Hand);
    let hand = put(&mut g, Q, "Forest", Zone::Hand);
    assert!(!g.has_subtype(land, "Island"));
    act(&mut g, Action::PlayLand { card: land });
    order(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert!(g.has_subtype(old, "Plains"));
    assert!(g.has_subtype(other, "Mountain"));
    for kind in ["Island", "Swamp"] {
        assert!(!g.has_subtype(hand, kind));
        for id in [old, other, land] {
            assert!(g.has_subtype(id, kind));
        }
    }
    let tap = |production| Action::TapGrantedMana {
        card: old,
        grantor: g.object_ref(old),
        production,
    };
    let blue = tap([0, 1, 0, 0, 0, 0]);
    let black = tap([0, 0, 1, 0, 0, 0]);
    for (action, color) in [
        (Action::TapMana { card: old }, BasicLandType::Plains),
        (blue.clone(), BasicLandType::Island),
        (black.clone(), BasicLandType::Swamp),
    ] {
        let mut branch = g.clone();
        branch.state.players[P.index()].mana = [0; 6];
        act(&mut branch, action);
        let mut expected = [0; 6];
        expected[color.index()] = 1;
        assert_eq!(branch.state.players[P.index()].mana, expected);
    }
    strip(&mut g, leviathan, land);
    assert!(g.has_subtype(other, "Island"));
    g.move_object(leviathan, Zone::Exile);
    reject(&mut g, blue);
    assert!(g.legal_actions().contains(&black));
    g.move_object(land, Zone::Graveyard);
    reject(&mut g, black);
}

#[test]
fn stormtide_restricts_both_sides_and_walks_past_an_ordinary_land() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let serpent = put(&mut g, owner, "Stormtide Leviathan", Zone::Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let flyer = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        put(&mut g, Q, "Forest", Zone::Battlefield);
        if owner == P {
            let mut combat = g.clone();
            blockers(&mut combat, serpent);
            reject(
                &mut combat,
                Action::Block {
                    blocker,
                    attacker: serpent,
                },
            );
        }
        attackers(&mut g);
        reject(&mut g, Action::Attack { card: bear });
        act(&mut g, Action::Attack { card: flyer });
        strip(&mut g, serpent, blocker);
        act(&mut g, Action::Attack { card: bear });
    }
}

#[test]
fn accursed_spirit_requires_an_artifact_or_shared_color_and_slyblade_trades_hexproof() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Accursed Spirit", Zone::Battlefield);
    let blade = put(&mut g, Q, "Xathrid Slyblade", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let mut combat = g.clone();
    blockers(&mut combat, attacker);
    reject(
        &mut combat,
        Action::Block {
            blocker: bear,
            attacker,
        },
    );
    for blocker in [blade, artifact] {
        act(&mut combat.clone(), Action::Block { blocker, attacker });
    }
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let mut before = g.clone();
    act(&mut before, Action::AnnounceCast { card: shock });
    reject(
        &mut before,
        Action::ChooseTarget {
            target: Target::Card(blade),
        },
    );
    act(&mut g, Action::Pass);
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, start(blade, 0));
    g.state.players[Q.index()].mana = [0, 0, 1, 0, 0, 3];
    activate(&mut g, blade, 0, None);
    assert!(g.keywords(blade).contains(Keywords::HEXPROOF));
    settle(&mut g);
    assert!(!g.keywords(blade).contains(Keywords::HEXPROOF));
    assert!(g.keywords(blade).contains(Keywords::DEATHTOUCH));
    assert!(g.keywords(blade).contains(Keywords::FIRST_STRIKE));
    let mut hit = g.clone();
    cast(&mut hit, shock, Some(Target::Card(blade)));
    settle(&mut hit);
    assert_eq!(hit.object_view(blade).zone, Zone::Graveyard);
    cleanup(&mut g);
    assert!(g.keywords(blade).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(blade).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(blade).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn chain_veil_uses_this_turn_history_and_grants_extra_activations_even_to_later_walkers() {
    let mut g = scenario(P);
    let veil = put(&mut g, P, "The Chain Veil", Zone::Battlefield);
    let mut unused = g.clone();
    unused.begin_step(Step::End);
    unused.prepare_triggers();
    settle(&mut unused);
    assert_eq!(unused.state.players[P.index()].life, 18);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, start(veil, 0));
    g.state.players[P.index()].mana[5] = 8;
    for remaining in [4, 0] {
        activate(&mut g, veil, 0, None);
        assert_eq!(g.state.players[P.index()].mana[5], remaining);
        assert!(g.object_view(veil).tapped);
        settle(&mut g);
        reject(&mut g, start(veil, 0));
        g.state.objects[veil as usize].tapped = false;
    }
    g.state.players[P.index()].mana = [0, 0, 1, 0, 1, 5];
    let walker = cast_permanent(&mut g, "Garruk, Apex Predator");
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 5);
    reject(&mut g, start(walker, 0));
    let another = put(&mut g, Q, "Garruk, Apex Predator", Zone::Battlefield);
    g.add_counter(another, CounterKind::Loyalty, 5);
    act(&mut g, start(walker, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    target(&mut g, Target::Card(another));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(another).zone, Zone::Graveyard);
    for _ in 0..2 {
        activate(&mut g, walker, 1, None);
        settle(&mut g);
    }
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 8);
    reject(&mut g, start(walker, 1));
    let beasts = g.controlled_token_ids(P).collect::<Vec<_>>();
    assert_eq!(beasts.len(), 2);
    for token in beasts {
        assert!(g.has_subtype(token, "Beast"));
        assert!(g.keywords(token).contains(Keywords::DEATHTOUCH));
        assert_eq!(g.object_view(token).colors, colors::BLACK);
        assert_eq!(stats(&g, token), (3, 3));
    }
    g.move_object(walker, Zone::Exile);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 20);
}

#[test]
fn garruk_gains_toughness_even_on_failed_destruction_but_needs_a_legal_target() {
    for (name, destroyed, toughness) in [("Sliver Hivelord", false, 5), ("Hill Giant", true, 3)] {
        let mut g = scenario(P);
        let walker = cast_permanent(&mut g, "Garruk, Apex Predator");
        let victim = put(&mut g, Q, name, Zone::Battlefield);
        activate(&mut g, walker, 2, Some(Target::Card(victim)));
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
        let mut stale = g.clone();
        stale.move_object(victim, Zone::Exile);
        settle(&mut stale);
        assert_eq!(stale.state.players[P.index()].life, 20);
        settle(&mut g);
        assert_eq!(g.on_battlefield(victim), !destroyed);
        assert_eq!(g.state.players[P.index()].life, 20 + toughness);
    }
}

#[test]
fn garruk_gives_the_opponent_an_emblem_that_boosts_only_their_direct_attackers() {
    let mut g = scenario(P);
    let walker = cast_permanent(&mut g, "Garruk, Apex Predator");
    reject(&mut g, start(walker, 3));
    g.add_counter(walker, CounterKind::Loyalty, 3);
    act(&mut g, start(walker, 3));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut g, Target::Player(Q));
    pay(&mut g);
    assert_eq!(g.object_view(walker).zone, Zone::Graveyard);
    settle(&mut g);
    for viewer in [P, Q] {
        assert!(
            g.observe(viewer)
                .objects
                .iter()
                .any(|row| row.zone == Zone::Command
                    && row.card == Card::from_catalogue_id(19454)
                    && row.controller == Q
                    && row.owner == Q)
        );
    }
    let ground = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut g, P, "Ornithopter", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let defender = put(&mut g, Q, "Garruk, Apex Predator", Zone::Battlefield);
    g.add_counter(defender, CounterKind::Loyalty, 5);
    let defender = g.object_ref(defender);
    attackers(&mut g);
    for card in [ground, artifact] {
        act(&mut g, Action::Attack { card });
    }
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: bear,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(stats(&g, ground), (8, 8));
    assert_eq!(stats(&g, artifact), (5, 7));
    assert_eq!(stats(&g, bear), (2, 2));
    assert!(g.keywords(artifact).contains(Keywords::TRAMPLE));
    assert!(!g.keywords(bear).contains(Keywords::TRAMPLE));
    cleanup(&mut g);
    assert_eq!(stats(&g, artifact), (0, 2));
    assert!(!g.keywords(artifact).contains(Keywords::TRAMPLE));
}

fn equip(g: &mut Game, source: CardId, ability: u16, bearer: CardId, cost: u32) {
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, cost - 1];
    reject(g, start(source, ability));
    g.state.players[P.index()].mana[5] += 1;
    activate(g, source, ability, Some(Target::Card(bearer)));
    settle(g);
    assert_eq!(
        g.object_view(source).attached_to,
        Some(g.object_ref(bearer))
    );
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn avarice_draw_belongs_to_the_bearer_but_transfer_belongs_to_the_equipment() {
    let mut g = scenario(P);
    let amulet = put(&mut g, P, "Avarice Amulet", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    equip(&mut g, amulet, 0, bear, 2);
    assert_eq!(stats(&g, bear), (4, 2));
    assert!(g.keywords(bear).contains(Keywords::VIGILANCE));
    g.change_controller(g.object_ref(bear), Q);
    g.state.active = Q;
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
    assert_eq!(g.state.stack.last().unwrap().controller, Q);
    let mut detached = g.clone();
    detached.move_object(amulet, Zone::Exile);
    settle(&mut detached);
    assert_eq!(detached.state.players[Q.index()].cards_drawn_this_turn, 1);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 0);
    let kill = put(&mut g, Q, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(bear)));
    resolve(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.object_view(amulet).controller, Q);
    assert_eq!(g.object_view(amulet).attached_to, None);
}

#[test]
fn haunted_plate_mail_checks_for_creatures_at_activation_and_returns_to_equipment_at_cleanup() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Haunted Plate Mail", Zone::Battlefield);
    let second = put(&mut g, P, "Haunted Plate Mail", Zone::Battlefield);
    put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let forest = put(&mut g, P, "Forest", Zone::Battlefield);
    let printed = g.object_view(first).card.activations()[0].cost;
    assert!(printed.mana_component && printed.generic == 0);
    act(&mut g, start(first, 0));
    reject(&mut g, Action::TapMana { card: forest });
    pay(&mut g);
    activate(&mut g, second, 0, None);
    settle(&mut g);
    for id in [first, second] {
        assert_eq!(stats(&g, id), (4, 4));
        assert!(g.has_subtype(id, "Spirit"));
        assert!(!g.has_subtype(id, "Equipment"));
        assert_ne!(g.current_kinds(id) & ARTIFACT_KIND, 0);
        reject(&mut g, start(id, 0));
    }
    activate(&mut g, first, 1, Some(Target::Card(second)));
    settle(&mut g);
    assert_eq!(g.object_view(first).attached_to, None);
    cleanup(&mut g);
    assert!(g.has_subtype(first, "Equipment"));
    assert_eq!(g.current_kinds(first) & CREATURE_KIND, 0);
    let mut ordinary = scenario(P);
    let mail = put(&mut ordinary, P, "Haunted Plate Mail", Zone::Battlefield);
    let bear = put(&mut ordinary, P, "Bear Cub", Zone::Battlefield);
    reject(&mut ordinary, start(mail, 0));
    equip(&mut ordinary, mail, 1, bear, 4);
    assert_eq!(stats(&ordinary, bear), (6, 6));
}

#[test]
fn shield_uses_its_own_controllers_live_creature_count_and_soup_needs_actual_damage() {
    let mut g = scenario(P);
    let soup = put(&mut g, P, "Hot Soup", Zone::Battlefield);
    let shield = put(&mut g, P, "Shield of the Avatar", Zone::Battlefield);
    let bearer = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    equip(&mut g, soup, 0, bearer, 3);
    equip(&mut g, shield, 0, bearer, 2);
    let mut combat = g.clone();
    blockers(&mut combat, bearer);
    reject(
        &mut combat,
        Action::Block {
            blocker,
            attacker: bearer,
        },
    );
    act(&mut g, Action::Pass);
    let shock = put(&mut g, Q, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(bearer)));
    let mut safe = g.clone();
    settle(&mut safe);
    assert!(safe.on_battlefield(bearer));
    assert_eq!(safe.object_view(bearer).damage, 0);
    g.change_controller(g.object_ref(shield), Q);
    resolve(&mut g);
    assert_eq!(g.object_view(bearer).damage, 1);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(soup, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(bearer).zone, Zone::Graveyard);
}

#[test]
fn grindclock_mills_by_charge_count_and_memento_checks_each_opposing_arrival() {
    let mut g = scenario(P);
    let clock = put(&mut g, P, "Grindclock", Zone::Battlefield);
    put(&mut g, P, "Profane Memento", Zone::Battlefield);
    let own = put(&mut g, P, "Bear Cub", Zone::Library);
    activate(&mut g, clock, 1, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Library);
    for expected in [1, 2] {
        g.state.objects[clock as usize].tapped = false;
        activate(&mut g, clock, 0, None);
        settle(&mut g);
        assert!(g.object_view(clock).tapped);
        assert_eq!(g.counter_count(clock, CounterKind::Charge), expected);
    }
    let milled = ["Hill Giant", "Shock", "Bear Cub"].map(|n| put(&mut g, Q, n, Zone::Library));
    g.state.objects[clock as usize].tapped = false;
    let mut friendly = g.clone();
    activate(&mut friendly, clock, 1, Some(Target::Player(P)));
    settle(&mut friendly);
    assert_eq!(friendly.object_view(own).zone, Zone::Graveyard);
    assert_eq!(friendly.state.players[P.index()].life, 20);
    activate(&mut g, clock, 1, Some(Target::Player(Q)));
    g.state.objects[clock as usize].tapped = false;
    activate(&mut g, clock, 0, None);
    resolve(&mut g);
    assert_eq!(g.counter_count(clock, CounterKind::Charge), 3);
    g.move_object(clock, Zone::Exile);
    resolve(&mut g);
    order(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert!(
        milled
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(g.state.players[P.index()].life, 22);
    let borrowed = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(borrowed), P);
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(borrowed)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
}

#[test]
fn armory_raises_a_blockers_power_above_the_doom_engines_cutoff_until_cleanup() {
    let mut g = scenario(P);
    let engine = put(&mut g, P, "Scuttling Doom Engine", Zone::Battlefield);
    let armory = put(&mut g, P, "Sacred Armory", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let block = Action::Block {
        blocker: bear,
        attacker: engine,
    };
    let mut small = g.clone();
    blockers(&mut small, engine);
    reject(&mut small, block.clone());
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, start(armory, 0));
    g.state.players[P.index()].mana[5] = 4;
    for power in [3, 4] {
        activate(&mut g, armory, 0, Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(stats(&g, bear), (power, 2));
        let mut bigger = g.clone();
        blockers(&mut bigger, engine);
        act(&mut bigger, block.clone());
    }
    cleanup(&mut g);
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn doom_engine_death_can_hit_either_planeswalker_or_the_opponent() {
    let mut g = scenario(P);
    let engine = put(&mut g, P, "Scuttling Doom Engine", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let walkers = [P, Q].map(|owner| {
        let id = put(&mut g, owner, "Garruk, Apex Predator", Zone::Battlefield);
        g.add_counter(id, CounterKind::Loyalty, 7);
        id
    });
    let kill = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(engine)));
    resolve(&mut g);
    for target in [Target::Player(P), Target::Card(bear)] {
        reject(&mut g, Action::ChooseTarget { target });
    }
    for id in walkers {
        let mut branch = g.clone();
        target(&mut branch, Target::Card(id));
        settle(&mut branch);
        assert_eq!(branch.counter_count(id, CounterKind::Loyalty), 1);
    }
    target(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 14);
}

#[test]
fn revoker_stops_both_soul_activations_and_each_grant_fixes_the_current_cohort() {
    for (zone, ability) in [(Zone::Battlefield, 0), (Zone::Graveyard, 1)] {
        let mut g = scenario(P);
        let soul = put(&mut g, P, "Soul of New Phyrexia", zone);
        let lock = revoker(&mut g, "Soul of New Phyrexia");
        let land = put(&mut g, P, "Forest", Zone::Battlefield);
        g.state.objects[land as usize].tapped = true;
        let friend = put(&mut g, P, "Grindclock", Zone::Battlefield);
        let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        reject(&mut g, start(soul, ability));
        g.move_object(lock, Zone::Exile);
        g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
        reject(&mut g, start(soul, ability));
        g.state.players[P.index()].mana[5] = 5;
        activate(&mut g, soul, ability, None);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        if zone == Zone::Graveyard {
            assert_eq!(g.object_view(soul).zone, Zone::Exile);
        } else {
            assert!(g.keywords(soul).contains(Keywords::TRAMPLE));
        }
        let early = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        settle(&mut g);
        let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.change_controller(g.object_ref(early), Q);
        for id in [land, friend, early] {
            assert!(g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        }
        for id in [foe, late] {
            assert!(!g.keywords(id).contains(Keywords::INDESTRUCTIBLE));
        }
        cleanup(&mut g);
        assert!(!g.keywords(friend).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn vault_exiles_itself_as_cost_and_spares_only_lands_even_among_indestructible_permanents() {
    let mut g = scenario(P);
    let vault = put(&mut g, P, "Perilous Vault", Zone::Battlefield);
    let lord = put(&mut g, Q, "Sliver Hivelord", Zone::Battlefield);
    let toy = put(&mut g, P, "Grindclock", Zone::Battlefield);
    let walker = put(&mut g, P, "Garruk, Apex Predator", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let citadel = put(&mut g, Q, "Darksteel Citadel", Zone::Battlefield);
    let land = put(&mut g, P, "Sliver Hive", Zone::Battlefield);
    g.state.objects[land as usize].tapped = true;
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, start(vault, 0));
    g.state.players[P.index()].mana[5] = 5;
    activate(&mut g, vault, 0, None);
    assert_eq!(g.object_view(vault).zone, Zone::Exile);
    assert!(g.on_battlefield(lord));
    settle(&mut g);
    for id in [lord, toy, walker] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert!(g.on_battlefield(land) && g.on_battlefield(citadel));
}
