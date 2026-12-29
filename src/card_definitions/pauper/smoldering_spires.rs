pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::PreventTargetsBlockingThisTurn],
    }],
    activated: &[ActivatedAbility::TAP_RED],
    ..CardRules::EMPTY
};
