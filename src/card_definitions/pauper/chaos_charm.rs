pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Wall.",
            targets: one(TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Subtype("Wall"),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Chaos Charm deals 1 damage to target creature.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::Damage(1)],
        },
        SpellMode {
            text: "Target creature gains haste until end of turn.",
            targets: one(TargetRule::Creature),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
