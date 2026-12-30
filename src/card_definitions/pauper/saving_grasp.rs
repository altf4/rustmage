pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::OwnedByController,
        }),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::WHITE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
