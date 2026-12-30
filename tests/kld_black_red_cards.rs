//! Played scenarios for Kaladesh's black and red definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;
const SERVO: Card = Card::from_catalogue_id(5487);

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn energy(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(ENERGY)
}

fn add_energy(game: &mut Game, player: Player, amount: u64) {
    game.state.players[player.index()].add_player_counter(ENERGY, amount);
}

fn put_cast(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn announced_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    if let Some(direct) = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::Activate { card: id, ability: index, target: bound, .. }
            if *id == card && *index == ability && *bound == target)
    }) {
        act(game, direct);
        return;
    }
    act(game, announced_ability(card, ability));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn attack(game: &mut Game, attacker: CardId) {
    game.begin_step(Step::BeginCombat);
    passes(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn reject(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let before = game.snapshot();
    let revision = game.revision();
    assert_eq!(game.apply(actor, action), Err(Error::IllegalAction));
    assert_eq!(game.snapshot(), before);
    assert_eq!(game.revision(), revision);
}

#[test]
fn exact_energy_spend_controls_the_two_removal_effects() {
    for (name, gained, is_damage) in [("Harnessed Lightning", 3, true), ("Die Young", 2, false)] {
        let mut game = scenario(P);
        add_energy(&mut game, P, 2);
        let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        put_cast(&mut game, P, name, Some(Target::Card(target)));
        passes(&mut game);
        assert_eq!(energy(&game, P), 2 + gained, "{name}");
        assert_eq!(
            game.observe(P).player_counter_choice.unwrap().maximum,
            2 + gained
        );
        assert!(game.observe(Q).player_counter_choice.is_none());
        reject(
            &mut game,
            Action::ChoosePlayerCounterAmount { amount: gained + 3 },
        );
        for paid in [0, 2] {
            let mut child = game.clone();
            act(
                &mut child,
                Action::ChoosePlayerCounterAmount { amount: paid },
            );
            assert_eq!(energy(&child, P), 2 + gained - paid, "{name}");
            let final_target = child.object_view(target);
            assert_eq!(
                final_target.damage,
                if is_damage { i128::from(paid) } else { 0 }
            );
            assert_eq!(
                final_target.toughness,
                if is_damage { 3 } else { 3 - i128::from(paid) }
            );
        }
    }
}

#[test]
fn thriving_attackers_gain_energy_then_choose_whether_to_grow() {
    for name in ["Thriving Grubs", "Thriving Rats"] {
        let mut game = scenario(P);
        let card = put_cast(&mut game, P, name, None);
        settle(&mut game);
        assert_eq!(energy(&game, P), 2, "{name}");
        game.state.objects[card as usize].summoning_sick = false;
        attack(&mut game, card);
        passes(&mut game);
        for accept in [true, false] {
            let mut child = game.clone();
            act(&mut child, Action::ChooseOptional { accept });
            assert_eq!(energy(&child, P), if accept { 0 } else { 2 }, "{name}");
            assert_eq!(
                child.counter_count(card, CounterKind::PlusOne),
                u64::from(accept),
                "{name}"
            );
        }
    }
}

#[test]
fn energy_activated_creatures_pay_exact_costs_and_only_the_renegade_taps() {
    let mut game = scenario(P);
    let renegade = put_cast(&mut game, P, "Aethertorch Renegade", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 4);
    game.state.objects[renegade as usize].summoning_sick = false;
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    reject(&mut game, announced_ability(renegade, 1));
    activate(&mut game, renegade, 0, Some(Target::Card(victim)));
    assert!(game.object_view(renegade).tapped);
    assert_eq!(energy(&game, P), 2);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
    game.state.objects[renegade as usize].tapped = false;
    add_energy(&mut game, P, 6);
    activate(&mut game, renegade, 1, Some(Target::Player(Q)));
    settle(&mut game);
    assert!(game.object_view(renegade).tapped);
    assert_eq!(energy(&game, P), 0);
    assert_eq!(game.state.players[Q.index()].life, 14);

    let artist = put_cast(&mut game, P, "Spontaneous Artist", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 1);
    game.state.objects[artist as usize].tapped = true;
    game.state.players[P.index()].mana = [0; 6];
    activate(&mut game, artist, 0, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(energy(&game, P), 0);
    assert!(game.object_view(victim).keywords.contains(Keywords::HASTE));
}

#[test]
fn energy_spell_rewards_the_gorger_once_per_gain_and_preserves_other_effects() {
    let mut game = scenario(P);
    let gorger = put_cast(&mut game, P, "Territorial Gorger", None);
    settle(&mut game);
    assert!(
        game.object_view(gorger)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    let hand_before = game.observe(P).players[P.index()].hand_count;
    put_cast(&mut game, P, "Live Fast", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(energy(&game, P), 2);
    assert_eq!(
        game.observe(P).players[P.index()].hand_count,
        hand_before + 2
    );
    let row = game.object_view(gorger);
    assert_eq!((row.power, row.toughness), (4, 4));
    assert_eq!(row.counters.plus_one, 0);
}

#[test]
fn hellion_end_step_payment_keeps_exact_source_and_declining_sacrifices_it() {
    let mut game = scenario(P);
    let hellion = put_cast(&mut game, P, "Lathnu Hellion", None);
    settle(&mut game);
    assert!(game.object_view(hellion).keywords.contains(Keywords::HASTE));
    assert_eq!(energy(&game, P), 2);
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    for accept in [true, false] {
        let mut child = game.clone();
        act(&mut child, Action::ChooseOptional { accept });
        assert_eq!(energy(&child, P), if accept { 0 } else { 2 });
        assert_eq!(
            child.object_view(hellion).zone,
            if accept {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn doorbuster_binds_its_blocker_before_the_energy_decision() {
    let mut game = scenario(P);
    let attacker = put_cast(&mut game, P, "Maulfist Doorbuster", None);
    settle(&mut game);
    assert_eq!(energy(&game, P), 2);
    game.state.objects[attacker as usize].summoning_sick = false;
    let blocker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut game, attacker);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blocker),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    passes(&mut game);
    for accept in [true, false] {
        let mut child = game.clone();
        act(&mut child, Action::ChooseOptional { accept });
        assert_eq!(energy(&child, P), if accept { 1 } else { 2 });
        assert_eq!(
            child
                .object_view(blocker)
                .keywords
                .contains(Keywords::CANT_BLOCK),
            accept
        );
    }
}

fn settle_triggers(game: &mut Game) {
    for _ in 0..40 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }))
            }
            Pending::Priority if !game.state.stack.is_empty() => act(game, Action::Pass),
            Pending::Priority => return,
            ref pending => panic!("unexpected decision {pending:?}"),
        }
    }
    panic!("triggers did not settle");
}

#[test]
fn fabricate_elects_exact_counter_or_servo_branches() {
    for (name, amount, menace) in [
        ("Ambitious Aetherborn", 1, false),
        ("Maulfist Squad", 1, true),
        ("Weaponcraft Enthusiast", 2, false),
        ("Marionette Master", 3, false),
    ] {
        let mut game = scenario(P);
        let source = put_cast(&mut game, P, name, None);
        passes(&mut game);
        let entering = game.object_view(source);
        assert_eq!(entering.zone, Zone::Battlefield, "{name}");
        assert_eq!(
            entering.keywords.contains(Keywords::MENACE),
            menace,
            "{name}"
        );
        assert_eq!(entering.counters.plus_one, 0, "{name}");
        passes(&mut game);
        for accept in [true, false] {
            let mut child = game.clone();
            act(&mut child, Action::ChooseOptional { accept });
            assert_eq!(
                child.counter_count(source, CounterKind::PlusOne),
                if accept { amount } else { 0 },
                "{name}"
            );
            let view = child.observe(P);
            let servos: Vec<_> = view
                .objects
                .iter()
                .filter(|row| {
                    row.card == SERVO && row.zone == Zone::Battlefield && row.controller == P
                })
                .collect();
            assert_eq!(
                servos.len() as u64,
                if accept { 0 } else { amount },
                "{name}"
            );
            assert!(servos.iter().all(|row| {
                row.is_token()
                    && row.is_creature()
                    && row.kinds & ARTIFACT_KIND != 0
                    && row.colors == 0
                    && (row.power, row.toughness) == (1, 1)
            }));
        }
    }
}

#[test]
fn marionette_master_drains_only_for_own_artifacts_leaving_for_graveyard() {
    let mut game = scenario(P);
    let master = put_cast(&mut game, P, "Marionette Master", None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(master).power, 4);
    let opponent_artifact = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let own_artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    game.move_object(opponent_artifact, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(own_artifact, Zone::Graveyard);
    game.prepare_triggers();
    if matches!(game.state.pending, Pending::Targets { .. }) {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
    }
    game.add_counter(master, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 15);
}

#[test]
fn marauder_moves_counters_from_a_noncreature_and_excludes_opposing_donors() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    game.add_counter(own, CounterKind::PlusOne, 3);
    game.add_counter(enemy, CounterKind::PlusOne, 2);
    let source = put_cast(&mut game, P, "Aetherborn Marauder", None);
    passes(&mut game);
    passes(&mut game);
    let keywords = game.object_view(source).keywords;
    assert!(keywords.contains(Keywords::FLYING) && keywords.contains(Keywords::LIFELINK));
    let own = game.object_ref(own);
    let enemy = game.object_ref(enemy);
    reject(&mut game, Action::ChooseEffectObject { object: enemy });
    act(&mut game, Action::ChooseEffectObject { object: own });
    act(
        &mut game,
        Action::ChooseCounterRemoval {
            counters: Counters::of(CounterKind::PlusOne, 2),
        },
    );
    act(&mut game, Action::FinishTargetCounterRemoval);
    assert_eq!(game.counter_count(own.card, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy.card, CounterKind::PlusOne), 2);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
}

#[test]
fn colony_upkeep_grows_and_loses_life_with_its_printed_block_restriction() {
    let mut game = scenario(P);
    let source = put_cast(&mut game, P, "Fretwork Colony", None);
    settle(&mut game);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::CANT_BLOCK)
    );
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[P.index()].life, 19);
}

#[test]
fn midnight_oil_sets_live_hand_size_draws_and_triggers_on_each_discard() {
    let mut game = scenario(P);
    let oil = put_cast(&mut game, P, "Midnight Oil", None);
    settle(&mut game);
    assert_eq!(game.counter_count(oil, CounterKind::Hour), 7);
    assert_eq!(
        game.observe(P).hand_size_timeline.unwrap().maximum,
        [Some(7), Some(7)]
    );
    game.begin_step(Step::Draw);
    game.prepare_triggers();
    let hand_before = game.observe(P).players[P.index()].hand_count;
    settle(&mut game);
    assert_eq!(
        game.observe(P).players[P.index()].hand_count,
        hand_before + 1
    );
    assert_eq!(game.counter_count(oil, CounterKind::Hour), 5);
    assert_eq!(
        game.observe(P).hand_size_timeline.unwrap().maximum,
        [Some(5), Some(7)]
    );
    game.begin_step(Step::Main1);
    put_cast(&mut game, P, "Faithless Looting", None);
    passes(&mut game);
    for _ in 0..2 {
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    }
    settle_triggers(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn essence_extraction_gains_life_independently_of_damage() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[target as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    put_cast(
        &mut game,
        P,
        "Essence Extraction",
        Some(Target::Card(target)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).damage, 3);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn make_obsolete_weakens_only_opposing_creatures_in_the_resolving_cohort() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    put_cast(&mut game, P, "Make Obsolete", None);
    settle(&mut game);
    let late = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(
        (game.object_view(own).power, game.object_view(own).toughness),
        (2, 2)
    );
    assert_eq!(
        (
            game.object_view(opposing).power,
            game.object_view(opposing).toughness
        ),
        (1, 1)
    );
    assert_eq!(
        (
            game.object_view(late).power,
            game.object_view(late).toughness
        ),
        (2, 2)
    );
}

#[test]
fn furious_reprisal_hits_two_exact_targets() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let card = put(&mut game, P, "Furious Reprisal", Zone::Hand);
    announce(&mut game, card, &[Target::Card(target), Target::Player(Q)]);
    settle(&mut game);
    assert_eq!(game.object_view(target).damage, 2);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn skyship_stalker_has_three_distinct_repeatable_mana_abilities() {
    let mut game = scenario(P);
    let source = put_cast(&mut game, P, "Skyship Stalker", None);
    settle(&mut game);
    game.state.players[P.index()].mana = [0, 0, 0, 4, 0, 0];
    for ability in [0, 0, 1, 2] {
        activate(&mut game, source, ability, None);
        settle(&mut game);
    }
    let source = game.object_view(source);
    assert_eq!((source.power, source.toughness), (5, 3));
    for keyword in [Keywords::FLYING, Keywords::FIRST_STRIKE, Keywords::HASTE] {
        assert!(source.keywords.contains(keyword));
    }
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn built_to_smash_requires_an_attacker_and_grants_trample_only_to_artifacts() {
    for (name, artifact, base) in [("Ornithopter", true, 0), ("Grizzly Bears", false, 2)] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let spell = put(&mut game, P, "Built to Smash", Zone::Hand);
        reject(&mut game, Action::AnnounceCast { card: spell });
        attack(&mut game, source);
        game.state.players[P.index()].mana[3] = 1;
        cast(&mut game, spell, Some(Target::Card(source)));
        settle(&mut game);
        let source = game.object_view(source);
        assert_eq!(source.power, base + 3, "{name}");
        assert_eq!(source.toughness, 5, "{name}");
        assert_eq!(
            source.keywords.contains(Keywords::TRAMPLE),
            artifact,
            "{name}"
        );
    }
}

#[test]
fn conditional_bonuses_follow_control_and_the_correct_permanent_kind() {
    let mut game = scenario(P);
    let bruiser = put_cast(&mut game, P, "Embraal Bruiser", None);
    settle(&mut game);
    let apprentice = put_cast(&mut game, P, "Inventor's Apprentice", None);
    settle(&mut game);
    let firebrand = put_cast(&mut game, P, "Renegade Firebrand", None);
    settle(&mut game);
    assert!(game.object_view(bruiser).tapped);
    assert!(
        !game
            .object_view(bruiser)
            .keywords
            .contains(Keywords::MENACE)
    );
    assert_eq!(game.object_view(apprentice).power, 1);
    assert!(
        !game
            .object_view(firebrand)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let enemy = put(
        &mut game,
        Q,
        "Chandra, Torch of Defiance",
        Zone::Battlefield,
    );
    game.add_counter(enemy, CounterKind::Loyalty, 5);
    assert!(
        !game
            .object_view(bruiser)
            .keywords
            .contains(Keywords::MENACE)
    );
    assert_eq!(game.object_view(apprentice).power, 1);
    assert!(
        !game
            .object_view(firebrand)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let walker = put(
        &mut game,
        P,
        "Chandra, Torch of Defiance",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    assert!(
        game.object_view(bruiser)
            .keywords
            .contains(Keywords::MENACE)
    );
    assert_eq!(
        (
            game.object_view(apprentice).power,
            game.object_view(apprentice).toughness
        ),
        (2, 3)
    );
    assert!(
        game.object_view(firebrand)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    assert_eq!(game.object_view(firebrand).power, 4);
    game.move_object(artifact, Zone::Graveyard);
    assert_eq!(game.object_view(apprentice).power, 1);
    assert!(
        !game
            .object_view(bruiser)
            .keywords
            .contains(Keywords::MENACE)
    );
}
