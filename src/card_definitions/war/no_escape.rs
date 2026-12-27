pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 1 | PLANESWALKER_KIND,
            excluded: 0,
        }),
        &[Instruction::CounterExile, Instruction::Scry(1)],
    ),
    ..CardRules::EMPTY
};
