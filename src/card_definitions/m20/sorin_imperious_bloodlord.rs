pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                },
                Instruction::IfSubjectSubtype {
                    subject: Subject::Targets,
                    subtype: "Vampire",
                    skip: 1,
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        subtype: Some("Vampire"),
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::Reflexive { ability: 0 },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::PutHandFiltered {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Subtype("Vampire"),
                ]),
                skip: 0,
            }],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(3), Instruction::gain_life(3)],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
