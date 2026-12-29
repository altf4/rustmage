pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ReturnToHand,
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        ],
    ),
    ..CardRules::EMPTY
};
