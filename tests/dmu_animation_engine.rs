//! Exact type-preserving animation with live layer-7b base values.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const ANIMATE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::AnimateTargetsWithManaValueBase],
    ),
    ..CardRules::EMPTY
};

#[test]
fn animation_retains_types_and_uses_live_mana_value_after_copy_and_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &ANIMATE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(game.object_view(recipient).kinds & (1 | 32), 1 | 32);
    assert_eq!(stats(&game, recipient), (2, 2));
    game.add_counter(recipient, CounterKind::PlusOne, 1);
    let exact = game.object_ref(recipient);
    game.apply_temporary_copy(
        exact,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(stats(&game, recipient), (5, 5));
    game.finish_cleanup();
    assert_eq!(game.object_ref(recipient), exact);
    assert_eq!(game.object_view(recipient).kinds & (1 | 32), 1 | 32);
    assert_eq!(stats(&game, recipient), (3, 3));
    game.move_object(recipient, Zone::Exile);
    game.move_object(recipient, Zone::Battlefield);
    assert_eq!(game.object_view(recipient).kinds & (1 | 32), 32);
}

const FLYING_LANDS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledPermanentAllKindsKeywords {
        kinds: 1 | 2,
        keywords: Keywords::FLYING,
    }],
}];
const LANDFALL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: FLYING_LANDS,
    extras: &CardExtras {
        static_ability_groups: FLYING_LANDS,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::LandEntersYou,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 2,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                minimum: Some(7),
                maximum: None,
            },
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 2,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::AnimateTargets(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: Some((3, 3)),
            keywords: Keywords::HASTE,
            duration: AnimationDuration::Permanent,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn landfall_rechecks_seven_lands_and_animation_retains_subtypes_and_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LANDFALL)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let animated = put(&mut game, player, "Forest", Zone::Battlefield);
    let spare = put(&mut game, player, "Mountain", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut game, player, "Island", Zone::Battlefield);
    }
    let seventh = put(&mut game, player, "Plains", Zone::Hand);
    act(&mut game, Action::PlayLand { card: seventh });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(animated),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut short = game.clone();
    short.move_object(spare, Zone::Exile);
    settle(&mut short);
    assert!(!short.is_creature(animated));
    settle(&mut game);
    assert!(
        game.keywords(animated)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert!(game.has_subtype(animated, "Forest"));
    assert!(game.has_subtype(animated, "Elemental"));
    assert_eq!(game.object_view(animated).kinds & 3, 3);
    assert_eq!(stats(&game, animated), (3, 3));
    game.finish_cleanup();
    game.move_object(source, Zone::Exile);
    assert_eq!(stats(&game, animated), (3, 3));
    assert!(game.keywords(animated).contains(Keywords::HASTE));
    assert!(!game.keywords(animated).contains(Keywords::FLYING));
}
