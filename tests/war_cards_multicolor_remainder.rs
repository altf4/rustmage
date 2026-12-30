//! Actual WAR cards using grouped targets, counters, and damage receipts.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn announce_modal(game: &mut Game, name: &str, mode: u16) {
    let card = put(game, P, name, Zone::Hand);
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode });
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn pick(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn complete_payment(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_triggers(game: &mut Game) {
    for _ in 0..48 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending_triggers.is_empty()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::ChooseTarget {
                        target: Target::Player(Q),
                    }
                    | Action::FinishStackTargets
            )
        });
    }
    panic!("48-action trigger resolution budget exhausted");
}

fn walker(game: &mut Game, player: Player, name: &str, loyalty: u64) -> CardId {
    let card = put(game, player, name, Zone::Battlefield);
    game.add_counter(card, CounterKind::Loyalty, loyalty);
    card
}

fn announce_casualties(game: &mut Game, mode: u16, targets: &[CardId]) {
    announce_modal(game, "Casualties of War", mode);
    for &id in targets {
        pick(game, Target::Card(id));
    }
    complete_payment(game);
}

fn enchanted_forest(name: &str) -> (Game, CardId, CardId, CardId) {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Forest", Zone::Battlefield);
    let wind = cast_named(&mut game, "Wind Zendikon", Some(Target::Card(land)));
    settle(&mut game);
    let aura = cast_named(&mut game, name, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).kinds, LAND_KIND | CREATURE_KIND);
    (game, land, wind, aura)
}

#[test]
fn casualties_of_war_checks_the_enchanted_object_between_modes() {
    let (mut base, land, wind, guide) = enchanted_forest("Elephant Guide");
    let staff = put(&mut base, P, "Sylvok Lifestaff", Zone::Battlefield);
    activate(&mut base, staff, 0);
    pick(&mut base, Target::Card(land));
    complete_payment(&mut base);
    settle(&mut base);
    assert_eq!(
        base.state.objects[staff as usize].attached_to,
        Some(base.object_ref(land))
    );

    // Destroy just the land, or destroy its animator immediately before it.
    // State-based actions do not detach either observer between modes.
    for (mode, targets, zone, life) in [
        (3, &[land][..], Zone::Hand, 23),
        (12, &[wind, land][..], Zone::Graveyard, 20),
    ] {
        let mut g = base.clone();
        announce_casualties(&mut g, mode, targets);
        finish_triggers(&mut g);
        assert_eq!(g.object_view(land).zone, zone);
        assert_eq!(g.object_view(guide).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].life, life);
        assert_eq!(g.controlled_token_ids(P).count(), 1, "mode {mode}");
        let elephant = g.controlled_token_ids(P).next().unwrap();
        assert!(g.has_subtype(elephant, "Elephant"));
    }
}

#[test]
fn casualties_of_war_does_not_recheck_enchant_artifact_on_departure() {
    let mut g = scenario(P);
    let mycosynth = put(&mut g, P, "Encroaching Mycosynth", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    cast_named(&mut g, "Viridian Harvest", Some(Target::Card(bear)));
    settle(&mut g);
    assert_ne!(g.object_view(bear).kinds & ARTIFACT_KIND, 0);

    announce_casualties(&mut g, 5, &[mycosynth, bear]);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].life, 26);
}

#[test]
fn casualties_of_war_does_not_recheck_enchant_land_on_departure() {
    let mut g = scenario(P);
    let ashaya = put(&mut g, P, "Ashaya, Soul of the Wild", Zone::Battlefield);
    let guardian = put(&mut g, P, "Grim Guardian", Zone::Battlefield);
    cast_named(&mut g, "Wind Zendikon", Some(Target::Card(guardian)));
    settle(&mut g);
    assert_ne!(g.object_view(guardian).kinds & LAND_KIND, 0);

    announce_casualties(&mut g, 9, &[ashaya, guardian]);
    settle(&mut g);
    assert_eq!(g.object_view(ashaya).zone, Zone::Graveyard);
    assert_eq!(g.object_view(guardian).zone, Zone::Hand);
}

#[test]
fn casualties_of_war_distinguishes_returning_the_aura_and_its_host() {
    for (name, host_zone, aura_zone) in [
        ("Angelic Destiny", Zone::Graveyard, Zone::Hand),
        ("Demonic Vigor", Zone::Hand, Zone::Graveyard),
        ("Ferocity of the Hunt", Zone::Battlefield, Zone::Graveyard),
    ] {
        let (mut g, land, wind, aura) = enchanted_forest(name);
        announce_casualties(&mut g, 12, &[wind, land]);
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, host_zone, "{name}");
        assert_eq!(g.object_view(aura).zone, aura_zone, "{name}");
        if host_zone == Zone::Battlefield {
            assert_eq!(g.object_view(land).kinds, LAND_KIND);
            assert!(g.object_view(land).tapped);
        }
    }
}

fn destroy_opponent_controlled_forest(name: &str) -> Game {
    let (mut g, land, wind, aura) = enchanted_forest(name);
    // Only the Forest changes control. P still owns it and controls the Aura.
    g.record_fixed_control_batch([(g.object_ref(land), Q)]);
    assert_eq!(g.object_view(land).controller, Q);
    assert_eq!(g.object_view(aura).controller, P);
    announce_casualties(&mut g, 12, &[wind, land]);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    g
}

#[test]
fn fate_foretold_draws_for_the_last_controller_even_if_the_land_stopped_being_a_creature() {
    let g = destroy_opponent_controlled_forest("Fate Foretold");
    // The Aura's controller drew on entry. The land's controller draws on death.
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
}

#[test]
fn impending_doom_damages_the_last_controller_after_the_land_loses_its_creature_type() {
    let g = destroy_opponent_controlled_forest("Impending Doom");
    assert_eq!(g.state.players[P.index()].life, 20);
    assert_eq!(g.state.players[Q.index()].life, 17);
}

#[test]
fn casualties_of_war_resolves_the_other_modes_when_one_target_leaves() {
    let mut game = scenario(P);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    announce_casualties(&mut game, 5, &[artifact, creature]);
    game.move_object(artifact, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn ral_pings_for_the_cast_and_the_next_committed_spell_copy() {
    let mut game = scenario(P);
    let ral = cast_named(&mut game, "Ral, Storm Conduit", None);
    settle(&mut game);
    activate(&mut game, ral, 1);
    complete_payment(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(ral, CounterKind::Loyalty), 2);

    cast_named(&mut game, "Shock", Some(Target::Player(Q)));
    finish_triggers(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 14);
    cast_named(&mut game, "Shock", Some(Target::Player(Q)));
    finish_triggers(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 11);
}

#[test]
fn roalesk_grows_another_creature_then_creates_two_independent_proliferations() {
    let mut game = scenario(P);
    let bear = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let roalesk = cast_named(&mut game, "Roalesk, Apex Hybrid", None);
    pass_pair(&mut game);
    assert!(!game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(roalesk),
    }));
    pick(&mut game, Target::Card(bear));
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 2);

    game.move_object(roalesk, Zone::Graveyard);
    game.prepare_triggers();
    pass_pair(&mut game);
    let select = Action::ProliferatePermanent {
        object: game.object_ref(bear),
    };
    act(&mut game, select.clone());
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 3);
    assert!(game.legal_actions().contains(&select));
    act(&mut game, select);
    act(&mut game, Action::FinishProliferate);
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 4);
}

#[test]
fn role_reversal_requires_a_live_shared_type_and_exchanges_both_controls() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let reversal = put(&mut game, P, "Role Reversal", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: reversal });
    pick(&mut game, Target::Card(own));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    pick(&mut game, Target::Card(enemy));
    complete_payment(&mut game);

    let mut departed = game.clone();
    departed.move_object(enemy, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.object_view(own).controller, P);
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, Q);
    assert_eq!(game.object_view(enemy).controller, P);
}

#[test]
fn rioters_resample_greatest_power_when_the_attack_trigger_resolves() {
    let mut game = scenario(P);
    let rioters = put(&mut game, P, "Rubblebelt Rioters", Zone::Battlefield);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    put(&mut game, P, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(rioters).contains(Keywords::HASTE));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: rioters });
    act(&mut game, Action::FinishAttackers);
    game.move_object(dragon, Zone::Exile);
    pass_pair(&mut game);
    assert_eq!(stats(&game, rioters), (2, 4));
}

#[test]
fn samuts_granted_haste_and_targeted_haste_have_different_durations() {
    let mut game = scenario(P);
    let samut = walker(&mut game, P, "Samut, Tyrant Smasher", 1);
    let target = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    assert!(game.keywords(other).contains(Keywords::HASTE));

    activate(&mut game, samut, 0);
    pick(&mut game, Target::Card(target));
    complete_payment(&mut game);
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    settle(&mut game);
    assert_eq!(game.object_view(samut).zone, Zone::Graveyard);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    assert!(!game.keywords(other).contains(Keywords::HASTE));
    assert_eq!(stats(&game, target), (4, 3));
}

#[test]
fn solar_blaze_uses_each_creatures_own_damage_source() {
    let mut game = scenario(P);
    let vampire = put(&mut game, P, "Vampire of the Dire Moon", Zone::Battlefield);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Solar Blaze", None);
    settle(&mut game);
    assert_eq!(game.object_view(vampire).zone, Zone::Graveyard);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 21);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn soul_diviner_removes_a_loyalty_counter_as_a_cost() {
    let mut game = scenario(P);
    let diviner = put(&mut game, P, "Soul Diviner", Zone::Battlefield);
    let friendly = walker(&mut game, P, "Ajani, Caller of the Pride", 3);
    let enemy = walker(&mut game, Q, "Chandra, Awakened Inferno", 6);
    activate(&mut game, diviner, 0);
    let enemy_object = game.object_ref(enemy);
    reject(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object: enemy_object,
            counter: CounterKind::Loyalty,
        },
    );
    let object = game.object_ref(friendly);
    act(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object,
            counter: CounterKind::Loyalty,
        },
    );
    complete_payment(&mut game);
    assert_eq!(game.counter_count(friendly, CounterKind::Loyalty), 2);
    assert_eq!(game.counter_count(enemy, CounterKind::Loyalty), 6);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert!(game.object_view(diviner).tapped);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn legionnaire_observes_its_own_controllers_spell_before_it_resolves() {
    let mut game = scenario(P);
    let legionnaire = put(
        &mut game,
        P,
        "Tenth District Legionnaire",
        Zone::Battlefield,
    );
    let teach = cast_named(&mut game, "Teach by Example", None);
    settle(&mut game);
    assert_eq!(game.object_view(teach).zone, Zone::Graveyard);
    cast_named(&mut game, "Shock", Some(Target::Card(legionnaire)));
    assert!(matches!(game.state.pending, Pending::OrderTriggers { .. }));
    let copy = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| item.source.is_none_or(|source| source.id != legionnaire))
        .expect("Teach by Example's delayed trigger")
        .id;
    act(&mut game, Action::PutTrigger { id: copy });
    let mut scry_count = 0;
    for _ in 0..24 {
        if game.state.stack.is_empty() && game.state.resolving.is_none() {
            break;
        }
        if let Some(keep) = game.legal_actions().into_iter().find(|action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        }) {
            scry_count += 1;
            assert_eq!(game.counter_count(legionnaire, CounterKind::PlusOne), 1);
            assert_eq!(game.object_view(legionnaire).damage, 0);
            act(&mut game, keep);
        } else {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
                )
            });
        }
    }
    assert_eq!(scry_count, 1);
    assert_eq!(game.object_view(legionnaire).zone, Zone::Graveyard);
}

#[test]
fn tyrants_scorn_limits_only_its_destruction_mode_by_mana_value() {
    let mut game = scenario(P);
    let dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    announce_modal(&mut game, "Tyrant's Scorn", 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(dragon),
        },
    );
    pick(&mut game, Target::Card(bear));
    complete_payment(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);

    announce_modal(&mut game, "Tyrant's Scorn", 1);
    pick(&mut game, Target::Card(dragon));
    complete_payment(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Hand);
}

#[test]
fn vraska_creates_an_assassin_and_rewards_the_exact_deathtouch_dealer() {
    let mut game = scenario(P);
    let vraska = cast_named(&mut game, "Vraska, Swarm's Eminence", None);
    settle(&mut game);
    activate(&mut game, vraska, 0);
    complete_payment(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(vraska, CounterKind::Loyalty), 3);
    let assassin = game
        .state
        .objects
        .iter()
        .position(|object| object.zone == Zone::Battlefield && object.card.has_subtype("Assassin"))
        .unwrap() as CardId;
    assert!(game.keywords(assassin).contains(Keywords::DEATHTOUCH));
    let walker = walker(&mut game, Q, "Ajani, Caller of the Pride", 3);
    let source = game.damage_source(assassin);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Card(walker),
        amount: 1,
        combat: false,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
    finish_triggers(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(assassin, CounterKind::PlusOne), 1);
}

#[test]
fn widespread_brutality_uses_the_grown_army_and_spares_other_armies() {
    let mut game = scenario(P);
    let own = spawn(&mut game, P, Card::GoblinArmyToken, Zone::Battlefield);
    let opposing = spawn(&mut game, Q, Card::GoblinArmyToken, Zone::Battlefield);
    game.add_counter(own, CounterKind::PlusOne, 1);
    game.add_counter(opposing, CounterKind::PlusOne, 1);
    let creature = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    cast_named(&mut game, "Widespread Brutality", None);
    settle(&mut game);
    assert!(game.object_view(own).has_subtype("Zombie"));
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 3);
    assert_eq!(game.object_view(opposing).damage, 0);
    assert_eq!(game.object_view(opposing).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}
