pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::Destroy],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17394)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
