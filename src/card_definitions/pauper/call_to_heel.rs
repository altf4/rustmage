pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
