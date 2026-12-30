pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::ANY
            }),
            predicate: &TargetPredicate::Snow,
        }),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
