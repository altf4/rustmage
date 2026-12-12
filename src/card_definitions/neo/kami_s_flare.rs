pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 64)),
        &[
            Instruction::Damage(3),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControlledModifiedCreatures),
                minimum: 1,
                skip: 1,
            },
            Instruction::DamageTargetController(2),
        ],
    ),
    ..CardRules::EMPTY
};
