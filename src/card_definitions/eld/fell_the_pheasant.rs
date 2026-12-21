pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[
            Instruction::Damage(5),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5246),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
