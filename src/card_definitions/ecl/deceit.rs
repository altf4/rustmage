pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 1,
                minimum: 2,
            },
            targets: TargetPlan::up_to(
                1,
                TargetRule::Object(ObjectTarget {
                    other: true,
                    nonland: true,
                    ..ObjectTarget::ANY
                }),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 2,
                minimum: 2,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
