pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::AddMana(ManaProduction::any_color(1))],
            )
        },
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(5))
            },
            one(TargetRule::CREATURE),
            &[Instruction::damage(5)],
        ),
    ],
    ..CardRules::EMPTY
};
