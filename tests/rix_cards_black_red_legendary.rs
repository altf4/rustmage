//! Exact Rivals legendary, planeswalker, and linked token behavior.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn select_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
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

fn attack(game: &mut Game, card: CardId) {
    game.state.objects[card as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

fn start_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

#[test]
fn angraths_ambusher_uses_the_live_angrath_planeswalker_type() {
    let mut game = scenario(P);
    let enemy = put(&mut game, Q, "Angrath, Captain of Chaos", Zone::Battlefield);
    game.add_counter(enemy, CounterKind::Loyalty, 5);
    let ambusher = cast_named(&mut game, "Angrath's Ambusher", None);
    settle(&mut game);
    assert_eq!(stats(&game, ambusher), (2, 3));
    let walker = game.object_ref(enemy);
    game.change_controller(walker, P);
    assert_eq!(stats(&game, ambusher), (4, 3));
    game.move_object(enemy, Zone::Exile);
    assert_eq!(stats(&game, ambusher), (2, 3));
}

#[test]
fn rekindling_phoenix_makes_a_token_with_an_exact_upkeep_reanimation() {
    let mut game = scenario(P);
    let phoenix = cast_named(&mut game, "Rekindling Phoenix", None);
    settle(&mut game);
    assert!(game.keywords(phoenix).contains(Keywords::FLYING));
    let opponent = put(&mut game, Q, "Rekindling Phoenix", Zone::Graveyard);
    let wrong_card = put(&mut game, P, "Shivan Dragon", Zone::Graveyard);
    game.move_object(phoenix, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    assert_eq!(game.object_view(token).card, Card::from_catalogue_id(12304));
    assert_eq!(stats(&game, token), (0, 1));
    assert!(game.object_view(token).has_subtype("Elemental"));

    start_step(&mut game, Step::Upkeep);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong_card),
        },
    );
    select_target(&mut game, Target::Card(phoenix));
    let mut stale = game.clone();
    stale.move_object(phoenix, Zone::Exile);
    stale.move_object(phoenix, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(token).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
    assert!(
        game.keywords(phoenix)
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    assert!(game.controlled_token_ids(P).next().is_none());
}

#[test]
fn tetzimoc_reveals_the_hand_source_and_destroys_only_marked_opposition() {
    let mut game = scenario(P);
    let hunter = put(&mut game, P, "Tetzimoc, Primal Death", Zone::Hand);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let unmarked = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    assert!(game.observe(Q).known_hand.is_empty());
    for card in [enemy, own] {
        activate(&mut game, hunter, 0);
        let exact = game.object_ref(hunter);
        assert!(game.observe(Q).known_hand.contains(&exact));
        select_target(&mut game, Target::Card(card));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).counters.get(CounterKind::Prey), 1);
        assert_eq!(game.object_view(hunter).zone, Zone::Hand);
    }
    cast(&mut game, hunter, None);
    settle(&mut game);
    assert!(game.keywords(hunter).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.object_view(unmarked).zone, Zone::Battlefield);
}

#[test]
fn tilonallis_summoner_pays_red_plus_x_then_checks_blessing_at_cleanup() {
    for blessed in [false, true] {
        let mut game = scenario(P);
        let summoner = put(&mut game, P, "Tilonalli's Summoner", Zone::Battlefield);
        let mountains = [0, 1, 2].map(|_| put(&mut game, P, "Mountain", Zone::Battlefield));
        if blessed {
            for _ in 0..4 {
                put(&mut game, P, "Forest", Zone::Battlefield);
            }
        }
        attack(&mut game, summoner);
        for card in mountains {
            act(&mut game, Action::TapMana { card });
        }
        pass_pair(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert!(declined.controlled_token_ids(P).next().is_none());
        act(&mut game, Action::ChooseX { value: 2 });
        act(
            &mut game,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 3, 0, 0],
            },
        );
        let defender = Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Player(Q),
        };
        while game.legal_actions().contains(&defender) {
            act(&mut game, defender.clone());
        }
        let tokens: Vec<_> = game.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), 2);
        for &token in &tokens {
            assert_eq!(stats(&game, token), (1, 1));
            assert!(game.object_view(token).tapped);
            assert!(
                game.state
                    .attackers
                    .iter()
                    .any(|attacker| attacker.card == token)
            );
        }
        assert_eq!(game.observe(P).players[P.index()].citys_blessing, blessed);
        start_step(&mut game, Step::End);
        settle(&mut game);
        assert_eq!(
            game.controlled_token_ids(P).count(),
            if blessed { 2 } else { 0 }
        );
    }
}

#[test]
fn twilight_prophet_reveals_and_moves_the_card_without_drawing() {
    let mut game = scenario(P);
    for _ in 0..9 {
        put(&mut game, P, "Forest", Zone::Battlefield);
    }
    let prophet = cast_named(&mut game, "Twilight Prophet", None);
    settle(&mut game);
    assert!(game.keywords(prophet).contains(Keywords::FLYING));
    let top = put(&mut game, P, "Hill Giant", Zone::Library);
    start_step(&mut game, Step::Upkeep);
    game.move_object(prophet, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(top)));
    assert_eq!(game.state.players[P.index()].life, 24);
    assert_eq!(game.state.players[Q.index()].life, 16);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
}

#[test]
fn vraskas_conquistador_rechecks_the_walkers_type_before_draining() {
    let mut game = scenario(P);
    let walker = cast_named(&mut game, "Vraska, Scheming Gorgon", None);
    settle(&mut game);
    let conquistador = put(&mut game, P, "Vraska's Conquistador", Zone::Battlefield);
    attack(&mut game, conquistador);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    select_target(&mut game, Target::Player(Q));
    let mut lost_walker = game.clone();
    lost_walker.move_object(walker, Zone::Exile);
    settle(&mut lost_walker);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(lost_walker.state.players[P.index()].life, 20);
    assert_eq!(lost_walker.state.players[Q.index()].life, 20);
}

#[test]
fn vraskas_scorn_loses_life_and_can_search_only_the_graveyard() {
    let mut game = scenario(P);
    let chosen = put(&mut game, P, "Vraska, Scheming Gorgon", Zone::Graveyard);
    let wrong = put(&mut game, P, "Vraska, Regal Gorgon", Zone::Graveyard);
    let library = game.state.players[P.index()].library.clone();
    cast_named(&mut game, "Vraska's Scorn", Some(Target::Player(Q)));
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 16);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(chosen).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: chosen });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert_eq!(game.state.players[P.index()].library, library);
}

#[test]
fn vraska_scheming_gorgon_grants_a_current_creature_cohort_a_lethal_nondamage_trigger() {
    let resolve_activation = |game: &mut Game| {
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
        settle(game);
    };
    let mut game = scenario(P);
    let spewer = put(&mut game, P, "Spear Spewer", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let walker = cast_named(&mut game, "Vraska, Scheming Gorgon", None);
    settle(&mut game);
    assert_eq!(
        game.object_view(walker).counters.get(CounterKind::Loyalty),
        5
    );
    let mut grow = game.clone();
    activate(&mut grow, walker, 0);
    resolve_activation(&mut grow);
    assert_eq!(stats(&grow, spewer), (1, 2));
    assert_eq!(stats(&grow, enemy), (2, 2));
    assert_eq!(
        grow.object_view(walker).counters.get(CounterKind::Loyalty),
        7
    );
    let mut destroy = game.clone();
    activate(&mut destroy, walker, 1);
    select_target(&mut destroy, Target::Card(enemy));
    resolve_activation(&mut destroy);
    assert_eq!(destroy.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(
        destroy
            .object_view(walker)
            .counters
            .get(CounterKind::Loyalty),
        2
    );

    game.add_counter(walker, CounterKind::Loyalty, 5);
    activate(&mut game, walker, 2);
    resolve_activation(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert!(game.keywords(spewer).contains(Keywords::DEATHTOUCH));
    let late = put(&mut game, P, "Spear Spewer", Zone::Battlefield);
    assert!(!game.keywords(late).contains(Keywords::DEATHTOUCH));
    activate(&mut game, late, 0);
    resolve_activation(&mut game);
    assert_eq!(game.outcome(), None);
    activate(&mut game, spewer, 0);
    resolve_activation(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}
