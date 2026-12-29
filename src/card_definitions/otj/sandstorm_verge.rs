pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(3))
                },
                one(TargetRule::CREATURE),
                &[Instruction::prevent_blocking(Subject::Targets)],
            )
        },
    ],
    ..CardRules::EMPTY
};
