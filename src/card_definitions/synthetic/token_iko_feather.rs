pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(0),
            predicate: &TargetPredicate::Subtype("Phoenix"),
        }),
        &[Instruction::return_targets(ReturnSpec::OWNER.tapped())],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
