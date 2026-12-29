pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Galian Beast — {0} — 3/2.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::GrantUntilEndTurn { ability: 0 },
                Instruction::SetBaseStats {
                    subject: Subject::Targets,
                    power: Some(3),
                    toughness: Some(2),
                },
            ],
        },
        SpellMode {
            text: "Death Gigas — {1} — 5/2.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::GrantUntilEndTurn { ability: 0 },
                Instruction::SetBaseStats {
                    subject: Subject::Targets,
                    power: Some(5),
                    toughness: Some(2),
                },
            ],
        },
        SpellMode {
            text: "Hellmasker — {3} — 7/2.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::GrantUntilEndTurn { ability: 0 },
                Instruction::SetBaseStats {
                    subject: Subject::Targets,
                    power: Some(7),
                    toughness: Some(2),
                },
            ],
        },
    ]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfDies),
        &[Instruction::ReturnGrantedSource {
            counter: None,
            role: None,
        }],
    )],
    mode_costs: Some(&[ManaCost::ZERO, generic(1), generic(3)]),
    ..CardRules::EMPTY
};
