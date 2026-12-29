pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Keyword(Keywords::FLYING),
        }),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16535)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
