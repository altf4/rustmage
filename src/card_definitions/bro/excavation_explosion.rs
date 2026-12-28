pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage(3),
            Instruction::create_tapped_tokens(Card::from_catalogue_id(6972), 1),
        ],
    ),
    ..CardRules::EMPTY
};
