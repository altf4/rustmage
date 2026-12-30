pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 4, 4)],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::GREEN),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
