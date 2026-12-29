pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Kinds(ARTIFACT_KIND),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Attacking creatures get +1/+0 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Attacking],
                effect: BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        },
        SpellMode {
            text: "Target creature with power 2 or less can't be blocked this turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::cannot_be_blocked(Subject::Targets)],
        },
    ]),
    ..CardRules::EMPTY
};
