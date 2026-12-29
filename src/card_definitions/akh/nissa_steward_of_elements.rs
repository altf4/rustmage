// Direct typed rules from the pinned Oracle and XMage sources.
const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::loyalty(amount),
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(2, TargetPlan::NONE, &[Instruction::scry(2)]),
        loyalty(
            0,
            TargetPlan::NONE,
            &[Instruction::SelectTopLandOrCreatureAtMost(
                AmountValue::SourceCounterQuantity(CounterKind::Loyalty),
            )],
        ),
        loyalty(
            -6,
            TargetPlan::up_to(2, TargetRule::your_permanent(LAND_KIND)),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::animate(
                    Subject::Targets,
                    &AnimationSpec {
                        artifact: false,
                        creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                        base: Some((5, 5)),
                        keywords: Keywords::FLYING.union(Keywords::HASTE),
                        duration: AnimationDuration::EndOfTurn,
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
