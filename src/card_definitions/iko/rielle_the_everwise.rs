const POWER: ScalingModifier = ScalingModifier::source(
    StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
    1,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(POWER)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FirstDiscardEachTurn,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::DiscardEventAmount,
        )],
    }],
    ..CardRules::EMPTY
};
