pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_TWO_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost {
                life: 1,
                ..ActivationCost::mana_and_tap(generic(2))
            },
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
