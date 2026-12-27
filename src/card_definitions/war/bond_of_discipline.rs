pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::TapCreatures(CreatureFilter {
                relation: 1,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
            Instruction::GrantControlledCreaturesThisTurn(Keywords::LIFELINK),
        ],
    ),
    ..CardRules::EMPTY
};
