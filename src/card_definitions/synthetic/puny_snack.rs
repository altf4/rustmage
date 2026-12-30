pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, -2)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1754)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
