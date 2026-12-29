pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -4, 0)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2988)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
