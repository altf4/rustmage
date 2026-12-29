const CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter::CREATURE];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                CREATURES,
                BattlefieldGroupEffect::Grow {
                    power: -1,
                    toughness: -1,
                    amount: AmountValue::Fixed(1),
                },
            ),
            Instruction::AffectBattlefieldGroup {
                filters: CREATURES,
                predicates: &[TargetPredicate::Colors(1 | 16)],
                effect: BattlefieldGroupEffect::Grow {
                    power: -2,
                    toughness: -2,
                    amount: AmountValue::Fixed(1),
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};
