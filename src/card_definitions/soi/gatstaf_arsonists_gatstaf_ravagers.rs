pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellsCastLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
