pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::DESTROY,
            Instruction::create_tokens(Card::from_catalogue_id(5324), 1),
        ],
    ),
    ..CardRules::EMPTY
};
