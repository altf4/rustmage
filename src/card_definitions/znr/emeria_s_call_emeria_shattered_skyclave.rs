pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(9595), 2),
            Instruction::GrantControlledCreaturesWithoutSubtypeUntilNextTurn {
                subtype: "Angel",
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
