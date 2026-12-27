pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Kinds(16),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Attacking creatures get +1/+0 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::AffectBattlefieldGroup {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                predicate: &TargetPredicate::Attacking,
                effect: BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 0,
                },
            }],
        },
        SpellMode {
            text: "Target creature with power 2 or less can't be blocked this turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            program: &[Instruction::CannotBeBlockedThisTurn(Subject::Targets)],
        },
    ]),
    ..CardRules::EMPTY
};
