pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card(9595),
                amount: 2,
                tapped: false,
            },
            Instruction::GrantControlledCreaturesWithoutSubtypeUntilNextTurn {
                subtype: "Angel",
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
