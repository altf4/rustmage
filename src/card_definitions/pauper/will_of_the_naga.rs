pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    ),
    extras: &CardExtras {
        has_delve: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
