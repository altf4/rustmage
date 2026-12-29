pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 0,
                minimum: 2,
            },
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            })),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 2,
                minimum: 2,
            },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                3,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(4, &[ChoiceColor::White; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
