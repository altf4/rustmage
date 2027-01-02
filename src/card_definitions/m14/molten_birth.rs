pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(10915), 2),
            Instruction::IfCoinFlipWon { skip: 1 },
            Instruction::ReturnResolvingSpellToHand,
        ],
    ),
    ..CardRules::EMPTY
};
