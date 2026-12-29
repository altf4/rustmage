pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(18)),
        &[
            Instruction::DESTROY,
            Instruction::ProhibitNonflyingBlocksThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
