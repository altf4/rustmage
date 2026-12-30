pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    remove: Some((Some(CounterKind::Oil), 1)),
                    ..ActivationCost::TAP
                },
                one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::Oil,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
