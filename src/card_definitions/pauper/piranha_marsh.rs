pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    }],
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};
