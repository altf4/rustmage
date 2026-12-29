pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        )
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
