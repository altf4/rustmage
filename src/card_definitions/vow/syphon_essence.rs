pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 1 | 64,
            excluded: 0,
        }),
        &[
            Instruction::Counter,
            Instruction::CreateTokens {
                token: Card(5346),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
