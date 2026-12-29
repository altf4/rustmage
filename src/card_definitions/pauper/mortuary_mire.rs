pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[Instruction::May { skip: 1 }, Instruction::TopLibrary],
    }],
    activated: &[ActivatedAbility::TAP_BLACK],
    ..CardRules::EMPTY
};
