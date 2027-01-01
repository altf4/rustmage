pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        &[Instruction::damage(2)],
    )],
    ..CardRules::EMPTY
};
