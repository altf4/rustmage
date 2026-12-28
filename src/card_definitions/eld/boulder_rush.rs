pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::grow(Subject::Targets, 2, 0)],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10499)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
