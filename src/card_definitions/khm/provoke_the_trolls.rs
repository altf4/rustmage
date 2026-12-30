pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(3),
                mode: DamageMode::Record(DamageRecord::Creatures),
            },
            Instruction::GrowRememberedDamagedCreatures {
                power: 5,
                toughness: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
