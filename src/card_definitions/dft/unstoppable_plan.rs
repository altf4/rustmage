// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                nonland: true,
                ..BattlefieldFilter::YOURS
            }]),
            BattlefieldGroupEffect::UNTAP,
        )],
    }],
    ..CardRules::EMPTY
};
