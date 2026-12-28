//! Free casting of an exact card copy from the original's actual public zone.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REPLAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::EnteredGraveyardThisTurn,
        })),
        &[Instruction::ExileTargetCopyCastFree],
    ),
    ..CardRules::EMPTY
};
const NO_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

const ATTACK_REPLAY: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: true,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::WithoutKinds(1),
            },
            predicate: &TargetPredicate::ManaValueLessThanSourcePower,
        })),
        program: &[Instruction::ExileTargetCopyCastFree],
    }],
    ..CardRules::EMPTY
};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn cast_copy(object: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    }
}

fn offer(game: &mut Game, player: Player, origin: Zone) -> ObjectRef {
    act(game, Action::Pass);
    act(game, Action::Pass);
    let offer = game.observe(player).resolution_free_casts.unwrap();
    assert_eq!(offer.origin, origin);
    assert_eq!(offer.remaining.len(), 1);
    offer.remaining[0]
}

#[test]
fn attack_target_rechecks_strict_live_power_and_freezes_power_before_departure() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ATTACK_REPLAY)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let helix = put(&mut game, opponent, "Lightning Helix", Zone::Graveyard);
    let same_value = put(&mut game, player, "Divination", Zone::Graveyard);
    let creature = put(&mut game, opponent, "Llanowar Elves", Zone::Graveyard);
    let land = put(&mut game, player, "Mountain", Zone::Graveyard);
    let debuff = put(&mut game, opponent, "Fleeting Distraction", Zone::Hand);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    for ineligible in [same_value, creature, land] {
        reject(&mut game, target(ineligible));
    }
    act(&mut game, target(helix));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }

    let mut shrunk = game.clone();
    if shrunk.actor() != Some(opponent) {
        act(&mut shrunk, Action::Pass);
    }
    cast(&mut shrunk, debuff, Some(Target::Card(source)));
    act(&mut shrunk, Action::Pass);
    act(&mut shrunk, Action::Pass);
    assert_eq!(stats(&shrunk, source).0, 2);
    let mut departed = shrunk.clone();
    departed.move_object(source, Zone::Graveyard);
    let mut phased = shrunk.clone();
    phased.phase_out_batch(&[source]);
    let mut stale_target = game.clone();
    stale_target.move_object(helix, Zone::Hand);
    stale_target.move_object(helix, Zone::Graveyard);
    for branch in [&mut shrunk, &mut departed, &mut phased, &mut stale_target] {
        settle(branch);
        assert_eq!(branch.object_view(helix).zone, Zone::Graveyard);
    }

    // With power still three on departure, that same target remains legal.
    game.move_object(source, Zone::Graveyard);
    let copy = offer(&mut game, player, Zone::Exile);
    assert_eq!(game.object_view(helix).zone, Zone::Exile);
    assert_eq!(
        game.object_view(copy.card).card,
        game.object_view(helix).card
    );
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(helix).zone, Zone::Exile);
    assert_eq!(game.object_view(copy.card).zone, Zone::Outside);
}

#[test]
fn both_graveyards_are_targetable_and_the_copy_stays_in_the_actual_origin() {
    let spell = Card::from_name("Opt").unwrap();
    let lock = Card::from_name("Authority of the Consuls").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &REPLAY), (lock, &NO_EXILE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let old = put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let recent = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    game.move_object(land, Zone::Graveyard);
    game.move_object(recent, Zone::Graveyard);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(old));
    reject(&mut game, target(land));
    act(&mut game, target(recent));
    pay(&mut game);

    let mut prevented = game.clone();
    spawn(&mut prevented, opponent, lock, Zone::Battlefield);
    let old_ref = game.object_ref(recent);

    let copy = offer(&mut game, player, Zone::Exile);
    assert_eq!(game.object_view(recent).zone, Zone::Exile);
    assert_eq!(game.object_view(copy.card).zone, Zone::Exile);
    let physical = game.object_ref(recent);
    reject(&mut game, cast_copy(physical));
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(game.object_view(recent).zone, Zone::Exile);

    let copy = offer(&mut prevented, player, Zone::Graveyard);
    assert_eq!(prevented.object_ref(recent), old_ref);
    assert_eq!(prevented.object_view(copy.card).zone, Zone::Graveyard);
    reject(&mut prevented, cast_copy(old_ref));
    prevented.state.players[player.index()].mana = [0; 6];
    let action = cast_copy(copy);
    let root = prevented.snapshot();
    let index = prevented
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = prevented.clone();
    indexed
        .apply_index(player, prevented.revision(), index)
        .unwrap();
    act(&mut prevented, action);
    assert_eq!(prevented.snapshot(), indexed.snapshot());
    indexed.restore(&root).unwrap();
    assert_eq!(indexed.snapshot(), root);
    if matches!(prevented.state.pending, Pending::PayCosts { .. }) {
        pay(&mut prevented);
    }
    if prevented
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut prevented, Action::FinishResolutionCasts);
    }
    let cast = prevented
        .state
        .stack
        .iter()
        .find(|item| item.source.is_some_and(|source| source.id == copy.card))
        .unwrap();
    assert_eq!(cast.cast.unwrap().origin, Zone::Graveyard);
    settle(&mut prevented);
    let token = prevented.object_view(copy.card);
    assert_eq!(token.zone, Zone::Battlefield);
    assert!(token.is_token());
    assert_eq!(token.controller, player);
    assert_eq!(prevented.object_ref(recent), old_ref);
    assert_eq!(prevented.object_view(recent).zone, Zone::Graveyard);
}

const RETURN_RECENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Permanent,
            },
            predicate: &TargetPredicate::EnteredGraveyardFromBattlefieldThisTurn,
        })),
        &[Instruction::ReturnTargets(ReturnSpec::OWNER.tapped())],
    ),
    ..CardRules::EMPTY
};

#[test]
fn battlefield_graveyard_targets_require_this_turns_exact_arrival() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &RETURN_RECENT)]);
    for group_size in [8, 192] {
        let p = Player::P1;
        let mut game = scenario(p);
        let old = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        game.move_object(old, Zone::Graveyard);
        game.begin_turn();
        game.state.step = Step::Main1;
        game.state.pending = Pending::Priority;
        game.state.priority = p;
        game.state.players[p.index()].mana = [8; 6];

        let mut valid = Vec::new();
        for _ in 0..group_size {
            let card = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
            game.move_object(card, Zone::Graveyard);
            valid.push(card);
        }
        let battle = put(&mut game, p, "Invasion of Zendikar", Zone::Battlefield);
        game.move_object(battle, Zone::Graveyard);
        let discarded = put(&mut game, p, "Bear Cub", Zone::Hand);
        game.move_object(discarded, Zone::Graveyard);
        let other_owner = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        game.move_object(other_owner, Zone::Graveyard);
        let stale = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        game.move_object(stale, Zone::Graveyard);
        game.move_object(stale, Zone::Exile);
        game.move_object(stale, Zone::Graveyard);

        let return_spell = spawn(&mut game, p, spell, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: return_spell });
        for prohibited in [old, discarded, other_owner, stale] {
            reject(&mut game, target(prohibited));
        }
        // A visit may scan objects and index arrivals once. An inner scan
        // of the arrival history for each candidate exceeds this allowance.
        Game::limit_next_legality_check(128 * game.state.objects.len());
        let menu = game.legal_action_space();
        assert!(!menu.manual_actions);
        assert_eq!(
            menu.choices
                .iter()
                .filter(|a| matches!(a, Action::ChooseTarget { .. }))
                .count(),
            group_size + 1,
        );
        assert!(menu.choices.contains(&target(battle)));
        let chosen = valid[group_size - 1];
        act(&mut game, target(chosen));
        pay(&mut game);
        let mut departed = game.clone();
        departed.move_object(chosen, Zone::Exile);
        departed.move_object(chosen, Zone::Graveyard);
        settle(&mut departed);
        assert_eq!(departed.object_view(chosen).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(chosen).zone, Zone::Battlefield);
        assert!(game.object_view(chosen).tapped);
    }
}
