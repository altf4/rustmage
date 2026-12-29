pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(3)),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(3),
            }),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
