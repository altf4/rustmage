pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            },
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
