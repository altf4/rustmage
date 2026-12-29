pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::PROTECTION_FROM_COLOR],
    }],
    activated: &[ActivatedAbility::TAP_WHITE],
    ..CardRules::EMPTY
};
