pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::create_tokens(Card(5618), 1)],
    )],
    ..CardRules::EMPTY
};
