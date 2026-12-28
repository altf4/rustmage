pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::HandNonlandsGainForetell {
            generic_reduction: 2,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouForetell,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 2, 0)],
    }],
    ..CardRules::EMPTY
};
