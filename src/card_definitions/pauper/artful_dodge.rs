pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::BLUE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
