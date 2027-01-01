pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::EXILE,
            Instruction::create_tokens(Card::from_catalogue_id(10352), 1),
        ],
    ),
    ..CardRules::EMPTY
};
