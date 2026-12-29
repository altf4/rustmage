pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::NamedStat {
                kind: CounterKind::Suspect,
                value: StatValue::GreatestPlayerCreatureCount,
            },
        }],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                remove: Some((Some(CounterKind::Suspect), 1)),
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
