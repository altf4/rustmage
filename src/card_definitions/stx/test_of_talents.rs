pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 12,
            excluded: 0,
        }),
        &[Instruction::CounterSpellThenSearchItsController],
    ),
    ..CardRules::EMPTY
};
