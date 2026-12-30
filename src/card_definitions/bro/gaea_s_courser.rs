pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                3,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
