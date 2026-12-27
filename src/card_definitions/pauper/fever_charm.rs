pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gains haste until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            }],
        },
        SpellMode {
            text: "Target creature gets +2/+0 until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 0,
            }],
        },
        SpellMode {
            text: "Fever Charm deals 3 damage to target Wizard creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Subtype("Wizard"),
            }),
            program: &[Instruction::Damage(3)],
        },
    ]),
    ..CardRules::EMPTY
};
