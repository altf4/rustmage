pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::damage_group(
                &[BattlefieldFilter::CREATURE_OR_PLANESWALKER],
                AmountValue::Fixed(20),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
