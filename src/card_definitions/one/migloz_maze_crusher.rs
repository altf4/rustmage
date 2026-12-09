const fn spend(
    amount: u32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: amount,
            mana_component: true,
            remove: Some((Some(CounterKind::Oil), amount)),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        spend(
            1,
            TargetPlan::NONE,
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
            }],
        ),
        spend(
            2,
            TargetPlan::NONE,
            &[Instruction::Grow {
                subject: Subject::Source,
                power: 2,
                toughness: 2,
            }],
        ),
        spend(3, one(object(16 | 32)), &[Instruction::Destroy]),
    ],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Oil, 5)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
