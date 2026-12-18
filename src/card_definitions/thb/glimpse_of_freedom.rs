pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
            },
            5,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
