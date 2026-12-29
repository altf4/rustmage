pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(1 | 16)),
        &[
            Instruction::ReturnToHand,
            Instruction::create_tokens(Card::from_catalogue_id(6973), 1),
        ],
    ),
    ..CardRules::EMPTY
};
