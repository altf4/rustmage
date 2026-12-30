pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 1)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
