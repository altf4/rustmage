pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageRemember {
                amount: AmountValue::Fixed(2),
                record: DamageRecord::Players,
            },
            Instruction::IfDealtDamageToPlayer { skip: 1 },
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
