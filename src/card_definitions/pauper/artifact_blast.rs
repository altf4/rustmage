pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 16,
            excluded: 0,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
