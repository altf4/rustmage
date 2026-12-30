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

fn target_trigger(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn finish_if_offered(game: &mut Game, action: Action) {
    if game.legal_actions().contains(&action) {
        act(game, action);
    }
}

#[test]
fn diabolic_tutor_searches_privately_and_liberating_combustion_reveals_exact_name() {
    let mut game = scenario(P);
    let hidden = put(&mut game, P, "Shock", Zone::Library);
    put_cast(&mut game, P, "Diabolic Tutor", None);
    passes(&mut game);
    assert!(game.observe(P).search_choice.is_some());
    assert!(game.observe(Q).search_choice.is_none());
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: hidden });
    finish_if_offered(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(hidden).zone, Zone::Hand);
    assert!(
        !game
            .observe(Q)
            .known_hand
            .contains(&game.object_ref(hidden))
    );

    let walker = put(&mut game, P, "Chandra, Pyrogenius", Zone::Graveyard);
    let wrong = put(&mut game, P, "Chandra, Torch of Defiance", Zone::Graveyard);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    put_cast(
        &mut game,
        P,
        "Liberating Combustion",
        Some(Target::Card(target)),
    );
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: walker });
    finish_if_offered(&mut game, Action::FinishSearch);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(walker))
    );
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn lost_legacy_exiles_matching_selected_cards_and_replaces_only_hand_cards() {
    let mut game = scenario(P);
    let hand = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let grave = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let library = put(&mut game, Q, "Bear Cub", Zone::Library);
    put_cast(&mut game, P, "Lost Legacy", Some(Target::Player(Q)));
    passes(&mut game);
    let choose_name = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name(name).unwrap()),
    };
    reject(&mut game, choose_name("Ornithopter"));
    reject(&mut game, choose_name("Forest"));
    act(&mut game, choose_name("Bear Cub"));
    assert!(game.observe(Q).effect_choice.is_none());
    for card in [hand, library] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(hand).zone, Zone::Exile);
    assert_eq!(game.object_view(library).zone, Zone::Exile);
    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
    assert_eq!(game.observe(Q).players[Q.index()].hand_count, 1);
}

#[test]
fn gonti_keeps_exact_private_cast_permission_after_leaving() {
    let mut game = scenario(P);
    let land = put(&mut game, Q, "Island", Zone::Library);
    let chosen = put(&mut game, Q, "Shock", Zone::Library);
    let keep = put(&mut game, Q, "Essence Scatter", Zone::Library);
    let top = put(&mut game, Q, "Murder", Zone::Library);
    let source = put_cast(&mut game, P, "Gonti, Lord of Luxury", None);
    passes(&mut game);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    target_trigger(&mut game, Target::Player(Q));
    passes(&mut game);
    let remaining = game.observe(P).library_selection.unwrap().remaining;
    assert_eq!(
        remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
        [top, keep, chosen, land]
    );
    assert!(game.observe(Q).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: chosen });
    act(&mut game, Action::FinishLibrarySelection);
    assert!(game.exiled_face_down(game.object_ref(chosen)));
    assert!(!game.observe(Q).objects.iter().any(|row| row.id == chosen));
    game.move_object(source, Zone::Graveyard);
    game.state.players[P.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceExile { card: chosen });
    target_trigger(&mut game, Target::Player(Q));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn combustible_gearhulk_gives_opponent_draw_or_mill_damage_choice() {
    let mut game = scenario(P);
    let physical =
        ["Hill Giant", "Opt", "Forest"].map(|name| put(&mut game, P, name, Zone::Library));
    let source = put_cast(&mut game, P, "Combustible Gearhulk", None);
    passes(&mut game);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::FIRST_STRIKE)
    );
    target_trigger(&mut game, Target::Player(Q));
    passes(&mut game);
    assert_eq!(game.actor(), Some(Q));
    for accept in [true, false] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        for card in physical {
            assert_eq!(
                branch.object_view(card).zone,
                if accept { Zone::Hand } else { Zone::Graveyard }
            );
        }
        assert_eq!(
            branch.state.players[Q.index()].life,
            if accept { 20 } else { 15 }
        );
    }
}

#[test]
fn noxious_gearhulk_gains_toughness_only_when_destruction_succeeds() {
    for (accept, indestructible, expected_life) in
        [(true, false, 24), (true, true, 20), (false, false, 20)]
    {
        let mut game = scenario(P);
        let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        game.add_counter(target, CounterKind::PlusOne, 1);
        if indestructible {
            game.state.objects[target as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        let source = put_cast(&mut game, P, "Noxious Gearhulk", None);
        passes(&mut game);
        assert!(game.object_view(source).keywords.contains(Keywords::MENACE));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        target_trigger(&mut game, Target::Card(target));
        passes(&mut game);
        let optional = Action::ChooseOptional { accept };
        if indestructible {
            assert!(!game.legal_actions().contains(&optional));
        } else {
            act(&mut game, optional);
        }
        assert_eq!(
            game.object_view(target).zone,
            if accept && !indestructible {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.state.players[P.index()].life, expected_life);
    }
}

#[test]
fn madcap_experiment_puts_first_artifact_into_play_and_counts_public_reveals() {
    let mut game = scenario(P);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Library);
    let middle = put(&mut game, P, "Forest", Zone::Library);
    let first = put(&mut game, P, "Shock", Zone::Library);
    put_cast(&mut game, P, "Madcap Experiment", None);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.object_view(middle).zone, Zone::Library);
    assert_eq!(game.object_view(first).zone, Zone::Library);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert!(game.observe(Q).zone_reveals.len() >= 3);
}

fn pay_sacrifices(game: &mut Game, donors: &[CardId]) {
    let mut donors = donors.iter();
    for _ in 0..20 {
        match game.state.pending {
            Pending::Priority => {
                assert!(donors.next().is_none());
                return;
            }
            Pending::CastCosts { .. } => choose(game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            }),
            Pending::PayCosts { .. } => pay(game),
            Pending::AdditionalCost { .. } => {
                let object = game.object_ref(*donors.next().expect("exact sacrifice"));
                act(game, Action::ChooseAdditionalCost { object });
            }
            ref pending => panic!("unexpected payment decision {pending:?}"),
        }
    }
    panic!("payment did not settle");
}

#[test]
fn sacrifice_spells_lock_the_exact_payment_and_distinct_effect() {
    for (name, draws) in [("Morbid Curiosity", true), ("Incendiary Sabotage", false)] {
        let mut game = scenario(P);
        let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
        let card = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        pay_sacrifices(&mut game, &[if draws { own } else { artifact }]);
        assert_eq!(game.object_view(victim).damage, 0);
        assert_eq!(
            game.object_view(if draws { own } else { artifact }).zone,
            Zone::Graveyard
        );
        settle(&mut game);
        assert_eq!(
            game.observe(P).players[P.index()].hand_count,
            if draws { 2 } else { 0 }
        );
        assert_eq!(
            game.object_view(victim).zone,
            if draws {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if !draws {
            assert_eq!(game.object_view(own).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn eliminate_binds_same_x_to_distinct_target_and_sacrifice_groups() {
    let mut game = scenario(P);
    let cost = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other_cost = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let source = put(&mut game, P, "Eliminate the Competition", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    pay_sacrifices(&mut zero, &[]);
    assert!(zero.state.stack.last().unwrap().targets.is_empty());
    settle(&mut zero);
    assert_eq!(zero.object_view(target).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseX { value: 2 });
    let repeats = Action::ChooseTarget {
        target: Target::Card(cost),
    };
    act(&mut game, repeats.clone());
    reject(&mut game, repeats);
    target_trigger(&mut game, Target::Card(target));
    pay_sacrifices(&mut game, &[cost, other_cost]);
    assert_eq!(game.object_view(cost).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other_cost).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn fateful_showdown_counts_damage_before_discard_and_draws_actual_discard_count() {
    let mut game = scenario(P);
    let first = put(&mut game, P, "Opt", Zone::Hand);
    let second = put(&mut game, P, "Murder", Zone::Hand);
    let draw = put(&mut game, P, "Shock", Zone::Library);
    put_cast(&mut game, P, "Fateful Showdown", Some(Target::Player(Q)));
    passes(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    act(&mut game, Action::Discard { card: first });
    act(&mut game, Action::Discard { card: second });
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert_eq!(game.observe(P).players[P.index()].hand_count, 2);
}

#[test]
fn harsh_scrutiny_reveals_hand_and_scries_even_without_a_creature() {
    for creature in [false, true] {
        let mut game = scenario(P);
        let noncreature = put(&mut game, Q, "Opt", Zone::Hand);
        let eligible = creature.then(|| put(&mut game, Q, "Grizzly Bears", Zone::Hand));
        let top = put(&mut game, P, "Mountain", Zone::Library);
        put_cast(&mut game, P, "Harsh Scrutiny", Some(Target::Player(Q)));
        passes(&mut game);
        assert!(
            game.observe(P)
                .known_hand
                .contains(&game.object_ref(noncreature))
        );
        if let Some(card) = eligible {
            let object = Some(game.object_ref(card));
            reject(&mut game, Action::ChooseHandCard { object: None });
            act(&mut game, Action::ChooseHandCard { object });
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        assert_eq!(
            game.state.players[P.index()].library.first().copied(),
            Some(top)
        );
    }
}

#[test]
fn disintegration_checks_artifact_after_destruction_and_uses_target_controller() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let only_artifact = put(&mut game, P, "Ornithopter", Zone::Battlefield);
    let mut own = game.clone();
    put_cast(
        &mut own,
        P,
        "Unlicensed Disintegration",
        Some(Target::Card(only_artifact)),
    );
    settle(&mut own);
    assert_eq!(own.object_view(only_artifact).zone, Zone::Graveyard);
    assert_eq!(own.state.players[P.index()].life, 20);

    put_cast(
        &mut game,
        P,
        "Unlicensed Disintegration",
        Some(Target::Card(victim)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn spark_uses_exact_exiled_mana_value_or_grants_an_ordinary_play() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let top = put(
            &mut game,
            P,
            if accept { "Opt" } else { "Mountain" },
            Zone::Library,
        );
        let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        put_cast(
            &mut game,
            P,
            "Spark of Creativity",
            Some(Target::Card(target)),
        );
        passes(&mut game);
        assert_eq!(game.object_view(top).zone, Zone::Exile);
        act(&mut game, Action::ChooseOptional { accept });
        assert_eq!(game.object_view(target).damage, i128::from(accept));
        if !accept {
            act(&mut game, Action::PlayLand { card: top });
            assert_eq!(game.object_view(top).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn chandra_pyrogenius_uses_each_loyalty_route_and_targets_player_or_walker() {
    let mut game = scenario(P);
    let walker = put_cast(&mut game, P, "Chandra, Pyrogenius", None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let opposing_walker = put(
        &mut game,
        Q,
        "Chandra, Torch of Defiance",
        Zone::Battlefield,
    );
    game.add_counter(opposing_walker, CounterKind::Loyalty, 7);
    let mut plus = game.clone();
    activate(&mut plus, walker, 0, None);
    settle(&mut plus);
    assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 7);
    assert_eq!(plus.state.players[Q.index()].life, 18);
    assert_eq!(plus.state.players[P.index()].life, 20);
    let mut minus = game.clone();
    activate(&mut minus, walker, 1, Some(Target::Card(victim)));
    settle(&mut minus);
    assert_eq!(minus.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(minus.object_view(victim).zone, Zone::Graveyard);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    for target in [Target::Player(Q), Target::Card(opposing_walker)] {
        let mut branch = game.clone();
        activate(&mut branch, walker, 2, Some(target));
        settle(&mut branch);
        assert_eq!(branch.object_view(walker).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(ally).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(victim).zone, Zone::Graveyard);
        let (life, loyalty) = if target == Target::Player(Q) {
            (14, 7)
        } else {
            (20, 1)
        };
        assert_eq!(branch.state.players[Q.index()].life, life);
        assert_eq!(
            branch.counter_count(opposing_walker, CounterKind::Loyalty),
            loyalty
        );
    }
}

#[test]
fn demon_of_dark_schemes_shrinks_others_counts_deaths_and_reanimates_tapped() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let survivor = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let demon = put_cast(&mut game, P, "Demon of Dark Schemes", None);
    settle_triggers(&mut game);
    assert!(game.object_view(demon).keywords.contains(Keywords::FLYING));
    assert_eq!(game.object_view(demon).power, 5);
    assert_eq!(game.object_view(survivor).toughness, 1);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(energy(&game, P), 2);
    reject(&mut game, announced_ability(demon, 0));
    add_energy(&mut game, P, 2);
    activate(&mut game, demon, 0, Some(Target::Card(victim)));
    settle(&mut game);
    let returned = game.object_view(victim);
    assert_eq!(returned.controller, P);
    assert_eq!(returned.owner, Q);
    assert!(returned.tapped && returned.zone == Zone::Battlefield);
    assert_eq!(energy(&game, P), 0);
}

#[test]
fn artifact_entry_triggers_optional_exact_graveyard_return_or_loot() {
    let mut grave = scenario(P);
    let daredevil = put(&mut grave, P, "Ovalchase Daredevil", Zone::Graveyard);
    put_cast(&mut grave, P, "Ornithopter", None);
    passes(&mut grave);
    passes(&mut grave);
    let mut decline = grave.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(daredevil).zone, Zone::Graveyard);
    act(&mut grave, Action::ChooseOptional { accept: true });
    assert_eq!(grave.object_view(daredevil).zone, Zone::Hand);
    let mut loot = scenario(P);
    put_cast(&mut loot, P, "Quicksmith Genius", None);
    settle(&mut loot);
    let land = put(&mut loot, P, "Mountain", Zone::Hand);
    let top = put(&mut loot, P, "Shock", Zone::Library);
    put_cast(&mut loot, P, "Ornithopter", None);
    passes(&mut loot);
    passes(&mut loot);
    let mut decline = loot.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    act(&mut loot, Action::Discard { card: land });
    finish_if_offered(&mut loot, Action::DeclineEffectPayment);
    settle(&mut loot);
    assert_eq!(loot.object_view(land).zone, Zone::Graveyard);
    assert_eq!(loot.object_view(top).zone, Zone::Hand);
}

#[test]
fn pia_nalaar_creates_a_thopter_pumps_artifact_creature_and_pays_artifact_cost() {
    let mut game = scenario(P);
    let pia = put_cast(&mut game, P, "Pia Nalaar", None);
    settle(&mut game);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.card == Card::from_catalogue_id(5266) && row.zone == Zone::Battlefield)
        .unwrap();
    assert!(token.keywords.contains(Keywords::FLYING) && token.is_creature() && token.is_token());
    assert_ne!(token.kinds & ARTIFACT_KIND, 0);
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 0));
    activate(&mut game, pia, 0, Some(Target::Card(token.id)));
    settle(&mut game);
    assert_eq!(game.object_view(token.id).power, 2);
    let defender = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    act(&mut game, announced_ability(pia, 1));
    target_trigger(&mut game, Target::Card(defender));
    pay_sacrifices(&mut game, &[token.id]);
    assert!(game.object_view(token.id).zone != Zone::Battlefield);
    settle(&mut game);
    assert!(
        game.object_view(defender)
            .keywords
            .contains(Keywords::CANT_BLOCK)
    );
}

#[test]
fn fanatic_grants_haste_when_crewing_and_engines_animate_only_owned_vehicles() {
    let mut game = scenario(P);
    let fanatic = put_cast(&mut game, P, "Speedway Fanatic", None);
    settle(&mut game);
    let vehicle = put_cast(&mut game, P, "Daredevil Dragster", None);
    settle(&mut game);
    assert!(game.object_view(fanatic).keywords.contains(Keywords::HASTE));
    game.begin_step(Step::BeginCombat);
    act(&mut game, announced_ability(vehicle, 0));
    let object = game.object_ref(fanatic);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    assert!(game.object_view(fanatic).tapped);
    passes(&mut game);
    assert!(!game.object_view(vehicle).is_creature());
    assert!(game.object_view(vehicle).keywords.contains(Keywords::HASTE));
    settle(&mut game);
    assert!(game.object_view(vehicle).is_creature());
    passes(&mut game);
    act(&mut game, Action::Attack { card: vehicle });
    act(&mut game, Action::FinishAttackers);
    assert!(game.observe(P).attackers.contains(&vehicle));
    let mut engines = scenario(P);
    let ally = put(&mut engines, P, "Bear Cub", Zone::Battlefield);
    let own = put(&mut engines, P, "Daredevil Dragster", Zone::Battlefield);
    let enemy = put(&mut engines, Q, "Daredevil Dragster", Zone::Battlefield);
    put_cast(&mut engines, P, "Start Your Engines", None);
    settle(&mut engines);
    let vehicle = engines.object_view(own);
    assert!(vehicle.is_creature());
    assert_eq!((vehicle.power, vehicle.toughness), (6, 4));
    assert_eq!(engines.object_view(ally).power, 4);
    assert!(!engines.object_view(enemy).is_creature());
}

#[test]
fn trafficker_remains_indestructible_when_counter_placement_is_prohibited() {
    for prohibited in [false, true] {
        let mut game = scenario(P);
        if prohibited {
            put(&mut game, Q, "Solemnity", Zone::Battlefield);
        }
        let trafficker = put_cast(&mut game, P, "Syndicate Trafficker", None);
        settle(&mut game);
        let artifact = put(&mut game, P, "Mind Stone", Zone::Battlefield);
        act(&mut game, announced_ability(trafficker, 0));
        pay_sacrifices(&mut game, &[artifact]);
        assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.counter_count(trafficker, CounterKind::PlusOne),
            if prohibited { 0 } else { 1 }
        );
        assert!(
            game.object_view(trafficker)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
}

#[test]
fn designs_optional_drain_and_artifact_threshold_bound_the_two_abilities() {
    let mut game = scenario(P);
    let designs = put_cast(&mut game, P, "Underhanded Designs", None);
    settle(&mut game);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    put_cast(&mut game, P, "Ornithopter", None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.state.players[Q.index()].life, 20);
    reject(&mut game, announced_ability(designs, 0));
    put_cast(&mut game, P, "Mind Stone", None);
    passes(&mut game);
    passes(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[Q.index()].life, 19);
    activate(&mut game, designs, 0, Some(Target::Card(target)));
    assert_eq!(game.object_view(designs).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}
