pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 1, 2)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::WHITE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
