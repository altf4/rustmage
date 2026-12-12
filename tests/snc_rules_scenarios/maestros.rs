//! Exact once-per-turn sacrificial graveyard cast permissions and stack exits.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAY: SourcePlayKind = SourcePlayKind::GraveyardCastSacrificeCreature;
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastFromGraveyardOnceEachOwnTurnBySacrificingCreature(
                CastFilter::InstantSorcery,
            ),
        ],
    }],
    ..CardRules::EMPTY
};

const CASUALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSpellsCasualty {
            kinds: 4 | 8,
            minimum: 2,
        }],
    }],
    ..CardRules::EMPTY
};

fn provider() -> Card {
    Card::from_name("Short Bow").unwrap()
}

fn cast_from(grave: CardId, from: ObjectRef, face: CastFace) -> Action {
    Action::AnnounceSourceGraveyard {
        card: grave,
        source: from,
        play_kind: PLAY,
        face,
        flash_surcharge: false,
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

fn pay_creature(game: &mut Game, creature: CardId) {
    let object = game.object_ref(creature);
    act(game, Action::ChooseAdditionalCost { object });
}

fn finish_simple_payment(game: &mut Game, creature: CardId) {
    act(game, Action::BeginOrderedCosts);
    select_clause(game, CastCostClause::OriginSacrificeCreature(None));
    pay_creature(game, creature);
    select_clause(game, CastCostClause::Mana);
    pay(game);
}

#[test]
fn graveyard_permission_is_exact_owned_once_per_own_turn_and_exile_survives_its_provider() {
    let _rules = fixture_rules::activate(&[(provider(), &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider_id = spawn(&mut game, player, provider(), Zone::Battlefield);
        let source = game.object_ref(provider_id);
        let spell = put(&mut game, player, "Shock", Zone::Graveyard);
        let other_spell = put(&mut game, player, "Shock", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Shock", Zone::Graveyard);
        let creature_spell = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let opponent_creature = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let action = cast_from(spell, source, CastFace::Normal);
        reject(&mut game, action.clone());
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second_provider = spawn(&mut game, player, provider(), Zone::Battlefield);
        let second_source = game.object_ref(second_provider);
        let counterspell = put(&mut game, player.other(), "Negate", Zone::Hand);
        reject(&mut game, cast_from(foreign, source, CastFace::Normal));
        reject(
            &mut game,
            cast_from(creature_spell, source, CastFace::Normal),
        );
        let mut opposing_turn = game.clone();
        opposing_turn.state.active = player.other();
        reject(&mut opposing_turn, action.clone());

        act(&mut game, action);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        act(&mut game, Action::BeginOrderedCosts);
        select_clause(&mut game, CastCostClause::OriginSacrificeCreature(None));
        let wrong = Action::ChooseAdditionalCost {
            object: game.object_ref(opponent_creature),
        };
        reject(&mut game, wrong);
        assert!(game.observe(player).source_play_uses.is_empty());
        let root = game.snapshot();
        let select = Action::ChooseAdditionalCost {
            object: game.object_ref(first),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == select)
            .unwrap();
        let mut branch = game.clone();
        branch
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(game.snapshot(), branch.snapshot());
        branch.restore(&root).unwrap();
        pay_creature(&mut branch, second);
        assert_eq!(branch.object_view(first).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second).zone, Zone::Battlefield);
        drop(branch);

        select_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        assert_eq!(game.observe(player).source_play_uses.len(), 1);
        let original = cast_from(other_spell, source, CastFace::Normal);
        let parallel = cast_from(other_spell, second_source, CastFace::Normal);
        reject(&mut game, original.clone());
        assert!(game.legal_actions().contains(&parallel));

        game.move_object(provider_id, Zone::Graveyard);
        act(&mut game, Action::Pass);
        cast(&mut game, counterspell, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert!(game.legal_actions().contains(&parallel));
        reject(&mut game, original);
        game.move_object(provider_id, Zone::Battlefield);
        let new_source = game.object_ref(provider_id);
        let renewed = cast_from(other_spell, new_source, CastFace::Normal);
        assert!(game.legal_actions().contains(&renewed));

        act(&mut game, renewed);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        finish_simple_payment(&mut game, second);
        settle(&mut game);
        assert_eq!(game.object_view(other_spell).zone, Zone::Exile);
        assert_eq!(game.state.players[player.other().index()].life, 18);
    }
}

#[test]
fn source_sacrifice_printed_sacrifice_and_casualty_all_pay_independently() {
    let casualty = Card::from_name("Relic of Legends").unwrap();
    let _rules = fixture_rules::activate(&[(provider(), &PROVIDER), (casualty, &CASUALTY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider_id = spawn(&mut game, player, provider(), Zone::Battlefield);
    spawn(&mut game, player, casualty, Zone::Battlefield);
    let spell = put(&mut game, player, "Corrupted Conviction", Zone::Graveyard);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let action = cast_from(spell, game.object_ref(provider_id), CastFace::Normal);
    reject(&mut game, action.clone());
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mut insufficient_for_copy = game.clone();
    act(&mut insufficient_for_copy, action.clone());
    reject(
        &mut insufficient_for_copy,
        Action::ChooseCasualty { pay: true },
    );
    let third = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, action);
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::BeginOrderedCosts);
    let mut reverse = game.clone();
    for (branch, costs) in [
        (
            &mut game,
            [
                CastCostClause::OriginSacrificeCreature(None),
                CastCostClause::Casualty(0),
                CastCostClause::Additional,
            ],
        ),
        (
            &mut reverse,
            [
                CastCostClause::Additional,
                CastCostClause::Casualty(0),
                CastCostClause::OriginSacrificeCreature(None),
            ],
        ),
    ] {
        for (cost, creature) in costs.into_iter().zip([first, second, third]) {
            select_clause(branch, cost);
            if let CastCostClause::Casualty(_) = cost {
                let invalid = Action::PayCasualty {
                    object: branch.object_ref(first),
                };
                reject(branch, invalid);
                let valid = Action::PayCasualty {
                    object: branch.object_ref(creature),
                };
                act(branch, valid);
            } else {
                pay_creature(branch, creature);
            }
        }
        select_clause(branch, CastCostClause::Mana);
        pay(branch);
        assert!(
            branch
                .state
                .stack
                .iter()
                .any(|item| item.kind == StackKind::Spell)
        );
        for creature in [first, second, third] {
            assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        }
        for _ in 0..24 {
            if branch.state.stack.is_empty() && branch.state.pending == Pending::Priority {
                break;
            }
            choose(branch, |action| {
                matches!(action, Action::PutTrigger { .. } | Action::Pass)
            });
        }
        assert_eq!(branch.object_view(spell).zone, Zone::Exile);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            4
        );
    }
}

#[test]
fn alternate_payment_and_adventure_permission_compose_with_the_sacrifice() {
    let _rules = fixture_rules::activate(&[(provider(), &PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider_id = spawn(&mut game, player, provider(), Zone::Battlefield);
    let source = game.object_ref(provider_id);
    let leyline = put(&mut game, player, "Leyline of Mutation", Zone::Battlefield);
    let adventure = put(
        &mut game,
        player,
        "Kellan, Inquisitive Prodigy",
        Zone::Graveyard,
    );
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    reject(&mut game, cast_from(adventure, source, CastFace::Normal));
    let cost = ManaCost {
        colored: [1, 1, 1, 1, 1, 0],
        generic: 0,
    };
    let alternative = Action::AnnounceCastWithManaAlternative {
        object: game.object_ref(adventure),
        provider: game.object_ref(leyline),
        face: CastFace::Adventure,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::SourcePlay {
            source,
            kind: PLAY,
            outside: false,
        },
    };
    act(&mut game, alternative);
    finish_simple_payment(&mut game, creature);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        cost.colored
    );
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::ZoneReplacement { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    for (effect, can_cast) in [
        (ZoneReplacementKind::Exile, false),
        (ZoneReplacementKind::AdventureExile, true),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        settle(&mut branch);
        assert_eq!(branch.object_view(adventure).zone, Zone::Exile);
        assert_eq!(branch.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(branch.can_play_adventure(player, adventure), can_cast);
    }
}
