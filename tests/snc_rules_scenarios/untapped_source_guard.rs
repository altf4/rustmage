//! An intervening untapped check uses live status and then exact source LKI.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SPIRIT: Card = Card::from_catalogue_id(5342);
const TAP_CREATURE: ResolutionCost = ResolutionCost {
    objects: Some(ResolutionObjectCost {
        cost: AdditionalCost {
            kind: EffectChoiceKind::TapPermanents(1),
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        },
        count: 1,
    }),
    ..ResolutionCost::FREE
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::SourceUntapped,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayCostsFor {
                players: PlayerSet::Opponent,
                costs: &[TAP_CREATURE],
                skip: 2,
            },
            Instruction::TapSource,
            Instruction::CreateTokens {
                token: SPIRIT,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_payment(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
    act(game, Action::PayResolutionMana { payment: [0; 6] });
    settle(game);
}

#[test]
fn the_opponent_may_pay_non_targeted_creature_tap_and_live_status_can_stop_it() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let tapped = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[foreign as usize].summoning_sick = true;
    game.state.objects[foreign as usize].gained_keywords = Keywords::HEXPROOF;
    game.state.objects[tapped as usize].tapped = true;

    let mut already_tapped = game.clone();
    already_tapped.tap_objects_as(player, &[source]);
    pass_pair(&mut already_tapped);
    assert_eq!(already_tapped.state.step, Step::BeginCombat);
    assert!(already_tapped.state.stack.is_empty());

    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::BeginCombat);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    let mut response = game.clone();
    response.tap_objects_as(player, &[source]);
    pass_pair(&mut response);
    assert_eq!(response.state.pending, Pending::Priority);
    assert_eq!(response.controlled_token_ids(player).count(), 0);
    assert!(!response.object_view(foreign).tapped);

    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player.other()));
    for card in [own, tapped] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.controlled_token_ids(player).count(), 0);
    assert!(!declined.object_view(source).tapped);
    assert!(!declined.object_view(foreign).tapped);

    choose_payment(&mut game, foreign);
    assert!(game.object_view(source).tapped);
    assert!(game.object_view(foreign).tapped);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
}

#[test]
fn departure_captures_the_sources_last_tapped_status_and_blink_does_not_replace_it() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let donor = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    pass_pair(&mut game);

    let mut gone_tapped = game.clone();
    gone_tapped.tap_objects_as(player, &[source]);
    gone_tapped.move_object(source, Zone::Graveyard);
    pass_pair(&mut gone_tapped);
    assert_eq!(gone_tapped.state.pending, Pending::Priority);
    assert_eq!(gone_tapped.controlled_token_ids(player).count(), 0);

    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    pass_pair(&mut game);
    choose_payment(&mut game, donor);
    assert!(!game.object_view(source).tapped);
    assert!(game.object_view(donor).tapped);
    assert_eq!(game.controlled_token_ids(player).count(), 1);
}
