pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            &[
                Instruction::Untap(Subject::Targets),
                Instruction::RemoveFromCombat(Subject::Targets),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
