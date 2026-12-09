//! Aura control and recipient control can change separately after a legal attachment.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: false,
    block: true,
    unless: Some(StepGuard::Expression {
        value: StatValue::AttachedToYourPermanent,
        minimum: Some(1),
        maximum: None,
    }),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::AttachedToYourPermanent,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
                keywords: Keywords::NONE,
            },
        },
        StaticAbilityFragment::CombatRestriction(0, RESTRICTION),
    ],
}];
const ENCHANT: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(ENCHANT),
    static_groups: GROUPS,
    extras: &CardExtras {
        aura: Some(ENCHANT),
        static_ability_groups: GROUPS,
        combat_restriction: Some(RESTRICTION),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn control_changes_phase_and_ability_removal_switch_both_sides_of_the_continuous_rule() {
    let card = Card::from_name("Cooped Up").unwrap();
    let _scope = fixture_rules::activate(&[(card, &AURA)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let aura = spawn(&mut game, player, card, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(stats(&game, target), (2, 2));
        assert!(game.combat_restricted(target, false));
        assert!(!game.combat_restricted(target, true));
        let checkpoint = game.snapshot();
        let aura_ref = game.object_ref(aura);
        let target_ref = game.object_ref(target);
        game.record_control(target_ref, player, None);
        assert_eq!(stats(&game, target), (4, 4));
        assert!(!game.combat_restricted(target, false));
        game.record_control(aura_ref, player.other(), None);
        assert_eq!(stats(&game, target), (2, 2));
        assert!(game.combat_restricted(target, false));
        game.phase_out_batch(&[aura]);
        assert!(!game.combat_restricted(target, false));
        game.restore(&checkpoint).unwrap();
        let mut blank_target = game.clone();
        blank_target.remove_abilities_exact(
            &[target_ref],
            aura_ref,
            player,
            AnimationDuration::EndOfTurn,
        );
        assert!(blank_target.combat_restricted(target, false));
        game.remove_abilities_exact(
            &[aura_ref],
            target_ref,
            player.other(),
            AnimationDuration::EndOfTurn,
        );
        assert!(!game.combat_restricted(target, false));
        game.record_control(target_ref, player, None);
        assert_eq!(stats(&game, target), (2, 2));
    }
}
