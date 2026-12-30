pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_LANDS,
            BattlefieldGroupEffect::UNTAP,
        )],
    )],
    ..CardRules::EMPTY
};
