// Direct typed behavior from pinned Oracle and XMage; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(6)),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ExcessDamage,
                minimum: 1,
                skip: 2,
            },
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::ExcessDamage),
        ],
    ),
    ..CardRules::EMPTY
};
