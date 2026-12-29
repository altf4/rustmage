pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras::TRANSFORMING,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
