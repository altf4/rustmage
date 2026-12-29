pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Subtype("Elf"),
            },
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Subtype("Soldier"),
            },
        ])),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    )],
    ..CardRules::EMPTY
};
