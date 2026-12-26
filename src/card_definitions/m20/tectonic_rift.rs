pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::ProhibitNonflyingBlocksThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
