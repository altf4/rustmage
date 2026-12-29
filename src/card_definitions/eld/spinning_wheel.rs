pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(5)),
            one(TargetRule::CREATURE),
            &[Instruction::Tap(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
