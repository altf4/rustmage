pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::NoSpellCastFromOwnHandThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
