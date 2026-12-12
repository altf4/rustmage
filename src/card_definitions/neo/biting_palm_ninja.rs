pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 2,
        colored: [0, 0, 1, 0, 0, 0],
    })],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Menace,
                    amount: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::RevealDamagedPlayerHandExileNonland],
        },
    ],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(CounterKind::Menace, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
