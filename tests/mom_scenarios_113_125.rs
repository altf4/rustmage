//! March of the Machine scenarios for collector numbers 113 through 125.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target_card(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn announce_activation(game: &mut Game, source: CardId) {
    choose(
        game,
        |action| matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == source),
    );
}

fn damage(game: &mut Game, dealer: CardId, target: Target, amount: i128, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target,
        amount,
        combat,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
}

fn transform_siege(game: &mut Game, battle: CardId) {
    let player = game.state.active;
    let dealer = put(game, player, "Hill Giant", Zone::Battlefield);
    let defense = game.counter_count(battle, CounterKind::Defense);
    damage(
        game,
        dealer,
        Target::Card(battle),
        i128::from(defense),
        false,
    );
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::SiegeDefeat
    );
    pass_pair(game);
    let object = game.object_ref(battle);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    pay(game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(game, Action::FinishResolutionCasts);
    }
    settle(game);
}

fn cast_siege(game: &mut Game, card: CardId) {
    cast(game, card, None);
    pass_pair(game);
}

#[test]
fn eldraine_discards_then_faeries_recheck_the_opponents_hand_at_upkeep() {
    let p = Player::P0;
    let mut game = scenario(p);
    let battle = put(
        &mut game,
        p,
        "Invasion of Eldraine // Prickle Faeries",
        Zone::Hand,
    );
    let cards = [(); 4].map(|_| put(&mut game, p.other(), "Forest", Zone::Hand));
    cast_siege(&mut game, battle);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p.other()));
    for &card in &cards[..2] {
        act(&mut game, Action::Discard { card });
    }
    for &card in &cards[..2] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.hand_count(p.other()), 2);
    transform_siege(&mut game, battle);
    assert!(game.keywords(battle).contains(Keywords::FLYING));
    game.state.active = p.other();
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let mut changed = game.clone();
    put(&mut changed, p.other(), "Forest", Zone::Hand);
    settle(&mut changed);
    assert_eq!(changed.state.players[p.other().index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn fiora_can_destroy_both_groups_and_marchesa_removes_all_target_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let battle = put(
        &mut game,
        p,
        "Invasion of Fiora // Marchesa, Resolute Monarch",
        Zone::Hand,
    );
    let legend = put(&mut game, p.other(), "Krenko, Mob Boss", Zone::Battlefield);
    let ordinary = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let permanent = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    game.add_counter(permanent, CounterKind::Charge, 3);
    game.add_counter(permanent, CounterKind::PlusOne, 2);
    cast_siege(&mut game, battle);
    let mut only_legendary = game.clone();
    act(&mut only_legendary, Action::ChooseMode { mode: 0 });
    settle(&mut only_legendary);
    assert!(only_legendary.on_battlefield(ordinary));
    assert_eq!(only_legendary.object_view(legend).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseMode { mode: 2 });
    settle(&mut game);
    for card in [legend, ordinary] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert!(game.on_battlefield(permanent));
    transform_siege(&mut game, battle);
    assert!(
        game.keywords(battle)
            .contains(Keywords::MENACE.union(Keywords::DEATHTOUCH))
    );

    let draw = put(&mut game, p, "Forest", Zone::Library);
    let mut damaged = game.clone();
    let foe = put(&mut damaged, p.other(), "Hill Giant", Zone::Battlefield);
    damage(&mut damaged, foe, Target::Player(p), 1, true);
    damaged.begin_step(Step::Upkeep);
    damaged.prepare_triggers();
    settle(&mut damaged);
    assert_eq!(damaged.object_view(draw).zone, Zone::Library);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].life, 19);

    game.state.objects[battle as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: battle });
    act(&mut game, Action::FinishAttackers);
    target_card(&mut game, permanent);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    for kind in [CounterKind::Charge, CounterKind::PlusOne] {
        assert_eq!(game.counter_count(permanent, kind), 0);
    }
}

#[test]
fn innistrad_flashes_in_then_deluge_exiles_either_kind_and_marks_creature_cards() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let battle = put(
        &mut game,
        p,
        "Invasion of Innistrad // Deluge of the Dead",
        Zone::Hand,
    );
    let hostile = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let noncreature = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(p));
    cast_siege(&mut game, battle);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    target_card(&mut game, hostile);
    settle(&mut game);
    assert_eq!(game.object_view(hostile).zone, Zone::Graveyard);
    game.state.active = p;
    game.give_priority();
    transform_siege(&mut game, battle);
    let zombies = |game: &Game| {
        game.controlled_token_ids(p)
            .filter(|&id| game.object_view(id).has_subtype("Zombie"))
            .count()
    };
    assert_eq!(zombies(&game), 2);
    for (card, count) in [(hostile, 3), (noncreature, 3)] {
        announce_activation(&mut game, battle);
        target_card(&mut game, card);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert_eq!(zombies(&game), count);
    }
}

#[test]
fn ulgrotha_excludes_itself_and_ravi_observes_only_the_opposing_death() {
    let p = Player::P0;
    let mut game = scenario(p);
    let battle = put(
        &mut game,
        p,
        "Invasion of Ulgrotha // Grandmother Ravi Sengir",
        Zone::Hand,
    );
    let friend = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast_siege(&mut game, battle);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(battle),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    transform_siege(&mut game, battle);
    for (card, expected) in [(friend, 0), (enemy, 1)] {
        damage(&mut game, battle, Target::Card(card), 2, false);
        settle(&mut game);
        assert_eq!(game.counter_count(battle, CounterKind::PlusOne), expected);
    }
    assert_eq!(game.state.players[p.index()].life, 24);
}

#[test]
fn black_removal_preserves_incubator_entry_and_requires_actual_damage_history() {
    let p = Player::P0;
    let mut game = scenario(p);
    let exile = put(&mut game, p, "Merciless Repurposing", Zone::Hand);
    let destroy = put(&mut game, p, "Mirrodin Avenged", Zone::Hand);
    let first = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let damaged = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let untouched = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let draw = put(&mut game, p, "Forest", Zone::Library);
    cast(&mut game, exile, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    let incubator = game.controlled_token_ids(p).next().unwrap();
    assert!(game.object_view(incubator).has_subtype("Incubator"));
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 3);
    damage(&mut game, untouched, Target::Card(damaged), 1, false);
    act(&mut game, Action::AnnounceCast { card: destroy });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(untouched),
        },
    );
    target_card(&mut game, damaged);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(damaged).zone, Zone::Graveyard);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
}

#[test]
fn freewheeler_uses_either_phyrexian_route_and_returns_an_opposing_permanent() {
    let p = Player::P0;
    let mut game = scenario(p);
    let front = put(
        &mut game,
        p,
        "Nezumi Freewheeler // Hideous Fleshwheeler",
        Zone::Hand,
    );
    let land = put(&mut game, p.other(), "Forest", Zone::Library);
    let expensive = put(&mut game, p.other(), "Hill Giant", Zone::Library);
    let instant = put(&mut game, p, "Shock", Zone::Library);
    cast(&mut game, front, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].library.len(), 6);
    assert_eq!(game.state.players[p.other().index()].library.len(), 7);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    let incarnation = game.object_ref(front);
    announce_activation(&mut game, front);
    let mut white = game.clone();
    for (case, route, life) in [
        (&mut white, ActivationCostRoute::Printed, 20),
        (&mut game, ActivationCostRoute::PhyrexianLife, 18),
    ] {
        let cost = case
            .observe(p)
            .cost_choices
            .into_iter()
            .find(|row| row.activation_route == Some(route))
            .unwrap()
            .index;
        act(case, Action::ChooseActivationCost { cost });
        pay(case);
        pass_pair(case);
        for card in [expensive, instant] {
            reject(
                case,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        target_card(case, land);
        settle(case);
        assert_eq!(case.object_ref(front), incarnation);
        assert_eq!(stats(case, front), (4, 5));
        assert!(case.keywords(front).contains(Keywords::MENACE));
        assert_eq!(case.object_view(land).controller, p);
        assert_eq!(case.object_view(land).owner, p.other());
        assert_eq!(case.object_view(land).zone, Zone::Battlefield);
        assert_eq!(case.state.players[p.index()].life, life);
    }
}

#[test]
fn nezumi_informant_is_untargeted_and_gargantua_draws_two_at_life_cost() {
    let p = Player::P0;
    let mut game = scenario(p);
    let rat = put(&mut game, p, "Nezumi Informant", Zone::Hand);
    let giant = put(&mut game, p, "Phyrexian Gargantua", Zone::Hand);
    let discard = put(&mut game, p.other(), "Forest", Zone::Hand);
    cast(&mut game, rat, None);
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p.other()));
    act(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    let before = game.hand_count(p);
    cast(&mut game, giant, None);
    settle(&mut game);
    assert_eq!(game.hand_count(p), before + 1);
    assert_eq!(game.state.players[p.index()].life, 18);
}

#[test]
fn pile_on_convokes_and_surveils_and_render_inert_removes_mixed_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let pile = put(&mut game, p, "Pile On", Zone::Hand);
    let render = put(&mut game, p, "Render Inert", Zone::Hand);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let donor = put(&mut game, p, "Burglar Rat", Zone::Battlefield);
    let artifact = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
    game.add_counter(artifact, CounterKind::Charge, 5);
    game.add_counter(artifact, CounterKind::PlusOne, 2);
    let keep = put(&mut game, p, "Forest", Zone::Library);
    let mill = put(&mut game, p, "Shock", Zone::Library);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut game, Action::AnnounceCast { card: pile });
    target_card(&mut game, enemy);
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Black,
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.object_view(donor).tapped);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    for (card, destination) in [
        (mill, LibraryDestination::Graveyard),
        (keep, LibraryDestination::Top),
    ] {
        act(&mut game, Action::ArrangeLibrary { card, destination });
    }
    assert_eq!(game.object_view(mill).zone, Zone::Graveyard);

    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
    cast(&mut game, render, Some(Target::Card(artifact)));
    pass_pair(&mut game);
    let mut counters = Counters::of(CounterKind::Charge, 3);
    counters.add(CounterKind::PlusOne, 2);
    act(&mut game, Action::ChooseCounterRemoval { counters });
    assert_eq!(game.counter_count(artifact, CounterKind::Charge), 2);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 0);
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
}

#[test]
fn scorn_blade_grants_the_sacrifice_activation_to_the_exact_other_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let donor = put(&mut game, p, "Scorn-Blade Berserker", Zone::Hand);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, donor, None);
    pass_pair(&mut game);
    let mut itself = game.clone();
    target_card(&mut itself, donor);
    settle(&mut itself);
    assert_eq!(stats(&itself, donor), (1, 2));
    assert!(itself.observe(p).self_granted_abilities.is_none());
    target_card(&mut game, other);
    settle(&mut game);
    assert_eq!(stats(&game, other), (3, 3));
    assert_eq!(stats(&game, donor), (0, 1));
    let granted = game.observe(p).self_granted_abilities.as_ref().unwrap()[0];
    let source = game.object_ref(other);
    act(
        &mut game,
        Action::AnnounceSelfGrantedAbility {
            source,
            grant_timestamp: granted.timestamp,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    assert!(game.on_battlefield(donor));
    settle(&mut game);
    announce_activation(&mut game, donor);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(p), 2);
}

#[test]
fn sheoldred_gates_transformation_and_the_saga_completes_all_chapters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Sheoldred // The True Scriptures", Zone::Hand);
    let fodder = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let later = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let friend = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let token = put(
        &mut game,
        p.other(),
        "@token/47a984d1dc0d0363f137a7dd",
        Zone::Battlefield,
    );
    let discard = [(); 3].map(|_| put(&mut game, p.other(), "Forest", Zone::Hand));
    for _ in 0..6 {
        put(&mut game, p.other(), "Forest", Zone::Graveyard);
    }
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(token);
    reject(&mut game, Action::Sacrifice { object });
    let object = game.object_ref(fodder);
    act(&mut game, Action::Sacrifice { object });
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    act(&mut game, activate);
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Lore), 1);
    target_card(&mut game, later);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(later).zone, Zone::Graveyard);

    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    for card in discard {
        act(&mut game, Action::Discard { card });
    }
    assert_eq!(game.state.players[p.other().index()].library.len(), 5);
    let reverse = game.object_ref(source);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    settle(&mut game);
    assert_ne!(game.object_ref(source), reverse);
    assert_eq!(stats(&game, source), (4, 5));
    for card in [fodder, later, friend] {
        assert!(game.on_battlefield(card));
        assert_eq!(game.object_view(card).controller, p);
    }
    assert!(game.on_battlefield(token));
}
