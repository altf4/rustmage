pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        escape_cost: Some((
            ManaCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
            },
            3,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
