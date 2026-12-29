pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            &[BattlefieldFilter::CREATURE],
            BattlefieldGroupEffect::Destroy,
        )],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            colored: [2, 0, 0, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
