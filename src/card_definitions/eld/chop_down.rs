pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::PowerAtLeast(4),
        }),
        &[Instruction::Destroy],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10368)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
