pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
        ],
    ),
    ..CardRules::EMPTY
};
