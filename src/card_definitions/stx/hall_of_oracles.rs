pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 1),
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::TAP,
                one(TargetRule::CREATURE),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
