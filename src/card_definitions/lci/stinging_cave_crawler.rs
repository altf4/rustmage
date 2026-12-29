pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                4,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::draw(1), Instruction::lose_life(1)],
    )],
    keywords: Keywords::DEATHTOUCH,
    ..CardRules::EMPTY
};
