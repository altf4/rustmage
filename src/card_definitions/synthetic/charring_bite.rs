pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
        }),
        &[Instruction::damage(5)],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(4723)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
