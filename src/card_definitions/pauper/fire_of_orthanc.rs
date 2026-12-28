pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(18)),
        &[
            Instruction::Destroy,
            Instruction::ProhibitNonflyingBlocksThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
