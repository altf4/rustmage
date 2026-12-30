pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
                one(TargetRule::CREATURE),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::MinusOne,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
