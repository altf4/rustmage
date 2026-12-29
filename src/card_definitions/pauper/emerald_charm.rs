pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Untap target permanent.",
            targets: one(object(0)),
            program: &[Instruction::Untap(Subject::Targets)],
        },
        SpellMode {
            text: "Destroy target non-Aura enchantment.",
            targets: one(TargetRule::Filtered {
                base: &object(32),
                predicate: &TargetPredicate::WithoutSubtype("Aura"),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Target creature loses flying until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::RemoveKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FLYING,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
