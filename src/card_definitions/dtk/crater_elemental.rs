pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(ManaCost::RED).with_self_sacrifice(),
            one(TargetRule::CREATURE),
            &[Instruction::damage(4)],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(StatValue::ControlledTotalCreaturePower, 8),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
                &[Instruction::SetBaseStats {
                    subject: Subject::Source,
                    power: Some(8),
                    toughness: None,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
