pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(1),
            Instruction::create_tokens(Card::from_catalogue_id(13274), 1),
        ],
    ),
    ..CardRules::EMPTY
};
