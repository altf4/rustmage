pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16)),
        &[Instruction::BlinkImmediately {
            counter: Some((CounterKind::PlusOne, 1)),
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
