pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 1 | 64,
            excluded: 0,
        }),
        &[
            Instruction::Counter,
            Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ]),
        ],
    ),

    ..CardRules::EMPTY
};
