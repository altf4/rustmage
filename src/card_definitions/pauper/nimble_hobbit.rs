pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::MayPayCosts {
                costs: &[
                    ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost::sacrifice(SacrificeFilter::FOOD),
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    },
                    ResolutionCost {
                        mana: ManaCost::with_symbols(2, &[ChoiceColor::White]),
                        ..ResolutionCost::FREE
                    },
                ],
                skip: 1,
            },
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
