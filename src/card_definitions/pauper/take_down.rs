pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Take Down deals 4 damage to target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Take Down deals 1 damage to each creature with flying.",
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
