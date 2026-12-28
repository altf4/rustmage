pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Destroy,
            Instruction::create_tokens(Card::from_catalogue_id(5302), 2),
        ],
    ),
    ..CardRules::EMPTY
};
