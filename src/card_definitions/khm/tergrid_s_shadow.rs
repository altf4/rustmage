pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::EachPlayerSacrificesCreatures(2)],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 2, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
