pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 1 | 32,
            excluded: 0,
        }),
        &[Instruction::CounterExile],
    ),
    ..CardRules::EMPTY
};
