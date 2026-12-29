pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::If {
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturesWithCounter(CounterKind::PlusOne),
                1,
            ),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    ..CardRules::EMPTY
};
