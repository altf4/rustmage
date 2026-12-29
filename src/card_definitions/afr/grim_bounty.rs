pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
        ],
    ),

    ..CardRules::EMPTY
};
