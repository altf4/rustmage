// Direct typed rules from the pinned Oracle and XMage sources.
const TRAMPLE: Instruction = Instruction::GrantKeywords {
    subject: Subject::Targets,
    keywords: Keywords::TRAMPLE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature gets +4/+0 and gains trample until end of turn",
            targets: one(TargetRule::Creature),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 4,
                    toughness: 0,
                },
                TRAMPLE,
            ],
        },
        SpellMode {
            text: "Two target creatures each get +2/+0 and gain trample until end of turn",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 2,
                max: 2,
            }),
            program: &[
                Instruction::Grow {
                    subject: Subject::Targets,
                    power: 2,
                    toughness: 0,
                },
                TRAMPLE,
            ],
        },
    ]),
    ..CardRules::EMPTY
};
