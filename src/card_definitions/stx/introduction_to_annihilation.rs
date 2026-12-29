pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::EXILE,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
