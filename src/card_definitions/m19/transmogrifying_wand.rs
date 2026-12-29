pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Charge, 3)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                remove: Some((Some(CounterKind::Charge), 1)),
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::DestroyTargetsRememberControllers,
                Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(11893)),
            ],
        )
    }],
    ..CardRules::EMPTY
};
