pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::gain_life(3),
            Instruction::create_tokens(Card::from_catalogue_id(13274), 3),
        ],
    ),
    ..CardRules::EMPTY
};
