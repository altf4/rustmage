pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                kinds: 2,
                ..BattlefieldFilter::YOURS
            }]),
            BattlefieldGroupEffect::Tap,
        )],
    }],
    ..CardRules::EMPTY
};
