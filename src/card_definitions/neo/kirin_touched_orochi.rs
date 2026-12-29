pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::NONE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::Modal(&[
                SpellMode {
                    text: "Exile target creature card from a graveyard.",
                    targets: one(TargetRule::graveyard(1, TargetRelation::Any)),
                    program: &[
                        Instruction::ExileTargetsRemember,
                        Instruction::IfRememberedExileMatches {
                            filter: LibrarySelectionFilter::Any,
                            skip: 1,
                        },
                        Instruction::Reflexive { ability: 1 },
                    ],
                },
                SpellMode {
                    text: "Exile target noncreature card from a graveyard.",
                    targets: one(TargetRule::Filtered {
                        base: &TargetRule::graveyard(0, TargetRelation::Any),
                        predicate: &TargetPredicate::WithoutKinds(1),
                    }),
                    program: &[
                        Instruction::ExileTargetsRemember,
                        Instruction::IfRememberedExileMatches {
                            filter: LibrarySelectionFilter::Any,
                            skip: 1,
                        },
                        Instruction::Reflexive { ability: 2 },
                    ],
                },
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(7492), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
