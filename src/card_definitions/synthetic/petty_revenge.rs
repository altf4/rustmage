pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerAtMost(3),
        }),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(1096)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
