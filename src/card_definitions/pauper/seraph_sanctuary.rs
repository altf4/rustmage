pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SubtypeAny(&["Angel"])),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    activated: &[ActivatedAbility::TAP_COLORLESS],
    ..CardRules::EMPTY
};
