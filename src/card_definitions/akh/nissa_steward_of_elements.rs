// Direct typed rules from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &[Instruction::scry(2)]),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::SelectTopLandOrCreatureAtMost(
                AmountValue::SourceCounterQuantity(CounterKind::Loyalty),
            )],
        ),
        ActivatedAbility::loyalty(
            -6,
            TargetPlan::up_to(2, TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                        base: Some((5, 5)),
                        keywords: Keywords::FLYING.union(Keywords::HASTE),
                        ..AnimationSpec::UNTIL_END_OF_TURN
                    },
                ),
            ],
        ),
    ],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Loyalty),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
