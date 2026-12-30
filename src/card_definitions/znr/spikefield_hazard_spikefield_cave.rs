pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage {
            amount: AmountValue::Fixed(1),
            mode: DamageMode::ExileIfDies(DamageExile::Permanents),
        }],
    ),
    ..CardRules::EMPTY
};
