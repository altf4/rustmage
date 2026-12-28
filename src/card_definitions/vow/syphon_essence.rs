pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 1 | 64,
            excluded: 0,
        }),
        &[
            Instruction::Counter,
            Instruction::create_tokens(Card(5346), 1),
        ],
    ),
    ..CardRules::EMPTY
};
