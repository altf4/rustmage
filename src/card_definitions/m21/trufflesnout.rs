pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Grow Trufflesnout",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        SpellMode::untargeted("Gain four life", &[Instruction::gain_life(4)]),
    ])])],
    ..CardRules::EMPTY
};
