pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::Destroy],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16535)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
