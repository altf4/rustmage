pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        2,
        &[ChoiceColor::Black],
    ))],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Menace,
                    amount: 1,
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::RevealDamagedPlayerHandExileNonland],
        ),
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
