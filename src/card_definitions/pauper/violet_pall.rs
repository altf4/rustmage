pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::WithoutColors(4),
        }),
        &[
            Instruction::Destroy,
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(15269),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
