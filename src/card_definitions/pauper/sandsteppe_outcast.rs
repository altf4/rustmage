pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Put a +1/+1 counter on this creature.",
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        SpellMode::untargeted(
            "Create a 1/1 white Spirit creature token with flying.",
            &[Instruction::create_tokens(Card(5342), 1)],
        ),
    ])])],
    ..CardRules::EMPTY
};
