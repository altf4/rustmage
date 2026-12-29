// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
const MODIFIER: ScalingModifier = ScalingModifier::source(
    StatValue::GroupsOf {
        value: &StatValue::GRAVEYARD_CARDS,
        size: printed_nonzero!(7),
    },
    2,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(MODIFIER)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Controller, 3)],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
