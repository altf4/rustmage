// Current Mountain scaling and first qualifying declaration; full sources pinned.
const MOUNTAIN_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter {
        subtype: Some("Mountain"),
        ..CountFilter::controlled(0)
    }),
    2,
    0,
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(MOUNTAIN_BONUS)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstAttackWithTotalPowerAtLeast(12),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::affect_group(BattlefieldGroup::ATTACKERS, BattlefieldGroupEffect::UNTAP),
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};
