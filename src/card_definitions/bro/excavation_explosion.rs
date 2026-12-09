pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(3),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(6972),
                amount: 1,
                tapped: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};
