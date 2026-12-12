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
                    targets: one(TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 1,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    }),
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
                        base: &TargetRule::Object {
                            zone: TargetZone::Graveyard,
                            kinds: 0,
                            relation: -1,
                            other: false,
                            nonland: false,
                            tapped: false,
                            min_mana: 0,
                            max_mana: u32::MAX,
                        },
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
            program: &[Instruction::CreateTokens {
                token: Card(7492),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::creature_you_control()),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
