pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -5, -5)],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::DISCARD),

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
