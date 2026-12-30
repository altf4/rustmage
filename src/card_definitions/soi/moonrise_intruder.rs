pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnyPlayerCastAtLeastTwoSpellsLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::TransformSource],
    )],
    ..CardRules::EMPTY
};
