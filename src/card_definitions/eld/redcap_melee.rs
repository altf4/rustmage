pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(4),
                mode: DamageMode::Record(DamageRecord::Permanents),
            },
            Instruction::IfDealtDamageToPermanentWithoutColor {
                color: ChoiceColor::Red,
                skip: 1,
            },
            Instruction::sacrifice(PlayerSet::Controller, SacrificeFilter::LAND, 1),
        ],
    ),
    ..CardRules::EMPTY
};
