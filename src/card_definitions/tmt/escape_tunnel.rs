// Complete pinned Oracle and XMage obligations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::BasicLand,
                1,
                true,
            ))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtMost(2),
            }),
            &[Instruction::cannot_be_blocked(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
