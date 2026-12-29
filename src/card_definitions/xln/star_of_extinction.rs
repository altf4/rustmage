pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::DESTROY,
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(20),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
