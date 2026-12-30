pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(1),
            Instruction::create_tokens(Card::from_catalogue_id(7236), 1),
        ],
    ),
    ..CardRules::EMPTY
};
