pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Deal 1 damage to each creature without flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                &[BattlefieldFilter {
                    without: Keywords::FLYING,
                    ..BattlefieldFilter::CREATURE
                }],
                AmountValue::Fixed(1),
            )],
        },
        SpellMode {
            text: "Deal 1 damage to each creature with flying.",
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter::CREATURE],
                predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: None,
                    target_amount: 0,
                },
            }],
        },
    ]),
    ..CardRules::EMPTY
};
