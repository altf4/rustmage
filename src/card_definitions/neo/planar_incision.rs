pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::BlinkImmediately {
            counter: Some((CounterKind::PlusOne, 1)),
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
