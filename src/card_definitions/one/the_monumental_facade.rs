const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Oil), 1)),
                ..TAP.cost
            },
            targets: one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Oil,
                1,
            )],
            sorcery: true,
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
