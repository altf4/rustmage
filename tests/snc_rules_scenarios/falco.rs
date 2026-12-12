//! Library-top custody and ordered counter payments for an exact permission.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter],
        },
    ],
    ..CardRules::EMPTY
};

fn provider() -> Card {
    Card::from_name("Short Bow").unwrap()
}

fn top_cast(game: &Game, source: ObjectRef, top: CardId) -> Action {
    Action::AnnounceLibraryTop {
        object: game.object_ref(top),
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
        permission: LibraryTopCastPermission {
            source,
            definition: provider(),
            ability: 1,
            copy_origin: None,
        },
    }
}

fn select_clause(game: &mut Game, cost: CastCostClause) {
    let player = game.actor().unwrap();
    let clause = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == cost && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

fn counter_choice(game: &Game, donor: CardId, counter: CounterKind) -> Action {
    Action::ChooseCreatureCounterCost {
        object: game.object_ref(donor),
        counter,
    }
}

fn shock_target(game: &mut Game, opponent: Player) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
}

fn finish_mana(game: &mut Game) {
    select_clause(game, CastCostClause::Mana);
    pay(game);
}

#[test]
fn private_top_casts_require_a_legal_counter_and_can_repeat_in_the_same_turn() {
    let _rules = fixture_rules::activate(&[(provider(), &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let id = spawn(&mut game, player, provider(), Zone::Battlefield);
        let source = game.object_ref(id);
        let land = put(&mut game, player, "Island", Zone::Library);
        let next = put(&mut game, player, "Shock", Zone::Library);
        let top = put(&mut game, player, "Shock", Zone::Library);
        let action = top_cast(&game, source, top);
        reject(&mut game, action.clone());
        let foreign = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        game.set_counters(foreign, Counters::of(CounterKind::Shield, 1));
        game.set_counters(id, Counters::of(CounterKind::Shield, 1));
        reject(&mut game, action.clone());
        let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let mut counters = Counters::of(CounterKind::Shield, 1);
        counters.set(CounterKind::Stun, 1);
        game.set_counters(donor, counters);
        let second_from_top = top_cast(&game, source, next);
        reject(&mut game, second_from_top);
        assert_eq!(
            game.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            game.object_ref(top)
        );
        assert!(game.observe(opponent).known_library_top[player.index()].is_none());
        let mut off_turn = game.clone();
        off_turn.state.active = opponent;
        assert!(off_turn.legal_actions().contains(&action));

        act(&mut game, action);
        shock_target(&mut game, opponent);
        act(&mut game, Action::BeginOrderedCosts);
        select_clause(&mut game, CastCostClause::OriginCounters(1));
        assert!(game.observe(player).known_library_top[player.index()].is_none());
        let invalid = counter_choice(&game, foreign, CounterKind::Shield);
        reject(&mut game, invalid);
        let invalid = counter_choice(&game, id, CounterKind::Shield);
        reject(&mut game, invalid);
        let select = counter_choice(&game, donor, CounterKind::Stun);
        let pending = game.snapshot();
        let mut indexed = game.clone();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == select)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&pending).unwrap();
        let alternate = counter_choice(&indexed, donor, CounterKind::Shield);
        act(&mut indexed, alternate);
        assert_eq!(indexed.counter_count(donor, CounterKind::Stun), 1);
        assert_eq!(game.counter_count(donor, CounterKind::Stun), 0);
        drop(indexed);
        finish_mana(&mut game);
        settle(&mut game);
        assert!(
            game.observe(player)
                .used_library_top_cast_permissions
                .is_empty()
        );
        assert_eq!(
            game.observe(player).known_library_top[player.index()]
                .unwrap()
                .object,
            game.object_ref(next)
        );
        assert!(game.observe(opponent).known_library_top[player.index()].is_none());

        let again = top_cast(&game, source, next);
        act(&mut game, again);
        shock_target(&mut game, opponent);
        act(&mut game, Action::BeginOrderedCosts);
        select_clause(&mut game, CastCostClause::OriginCounters(1));
        let select = counter_choice(&game, donor, CounterKind::Shield);
        act(&mut game, select);
        finish_mana(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 16);
        let no_land = top_cast(&game, source, land);
        reject(&mut game, no_land);
        assert_eq!(game.object_view(land).zone, Zone::Library);
    }
}

#[test]
fn counter_removal_and_existing_casualty_allow_both_orders_and_use_live_power() {
    let _rules = fixture_rules::activate(&[(provider(), &PROVIDER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let id = spawn(&mut game, player, provider(), Zone::Battlefield);
    let silverquill = put(
        &mut game,
        player,
        "Silverquill, the Disputant",
        Zone::Battlefield,
    );
    game.state.objects[silverquill as usize].growth.power = -4;
    let casualty_candidate = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    game.state.objects[casualty_candidate as usize].growth.power = -1;
    game.set_counters(casualty_candidate, Counters::of(CounterKind::PlusOne, 1));
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[donor as usize].growth.power = -2;
    game.set_counters(donor, Counters::of(CounterKind::Shield, 1));
    let top = put(&mut game, player, "Shock", Zone::Library);
    let action = top_cast(&game, game.object_ref(id), top);
    act(&mut game, action);
    act(&mut game, Action::ChooseCasualty { pay: true });
    shock_target(&mut game, opponent);
    act(&mut game, Action::BeginOrderedCosts);

    for counter_first in [false, true] {
        let mut branch = game.clone();
        let casualty_payment = Action::PayCasualty {
            object: branch.object_ref(casualty_candidate),
        };
        if counter_first {
            select_clause(&mut branch, CastCostClause::OriginCounters(1));
            let ruins_casualty = counter_choice(&branch, casualty_candidate, CounterKind::PlusOne);
            reject(&mut branch, ruins_casualty);
            let valid = counter_choice(&branch, donor, CounterKind::Shield);
            act(&mut branch, valid);
            select_clause(&mut branch, CastCostClause::Casualty(0));
            act(&mut branch, casualty_payment);
        } else {
            select_clause(&mut branch, CastCostClause::Casualty(0));
            act(&mut branch, casualty_payment);
            select_clause(&mut branch, CastCostClause::OriginCounters(1));
            let valid = counter_choice(&branch, donor, CounterKind::Shield);
            act(&mut branch, valid);
        }
        finish_mana(&mut branch);
        assert_eq!(branch.object_view(casualty_candidate).zone, Zone::Graveyard);
        assert_eq!(branch.counter_count(donor, CounterKind::Shield), 0);
        for _ in 0..24 {
            if branch.state.stack.is_empty() && branch.state.pending == Pending::Priority {
                break;
            }
            choose(&mut branch, |action| {
                matches!(
                    action,
                    Action::PutTrigger { .. } | Action::Pass | Action::FinishStackTargets
                )
            });
        }
        assert_eq!(branch.state.players[opponent.index()].life, 16);
        assert_eq!(branch.object_view(top).zone, Zone::Graveyard);
    }
}
