pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::PreventNextControllerUntap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::TAP_BLUE],
    ..CardRules::EMPTY
};
