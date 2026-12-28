pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::DamageRemember {
                amount: AmountValue::Fixed(3),
                record: DamageRecord::Creatures,
            },
            Instruction::GrowRememberedDamagedCreatures {
                power: 5,
                toughness: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
