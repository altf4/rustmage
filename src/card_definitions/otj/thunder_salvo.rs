pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::damage_amount(AmountValue::Sum(&[
            AmountValue::Fixed(2),
            AmountValue::OtherSpellsCastThisTurn,
        ]))],
    ),
    ..CardRules::EMPTY
};
