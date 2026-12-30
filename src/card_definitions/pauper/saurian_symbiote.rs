pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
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
            "Create a 1/1 green Saproling creature token.",
            &[Instruction::create_tokens(Card(6979), 1)],
        ),
    ])])],
    ..CardRules::EMPTY
};
