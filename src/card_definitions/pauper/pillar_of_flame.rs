pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage {
            amount: AmountValue::Fixed(2),
            mode: DamageMode::ExileIfDies(DamageExile::Creatures),
        }],
    ),
    ..CardRules::EMPTY
};
