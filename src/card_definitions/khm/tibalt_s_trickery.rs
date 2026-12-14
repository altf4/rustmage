pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterTargetThenMillAndCastDifferentName],
    ),
    ..CardRules::EMPTY
};
