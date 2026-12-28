pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 1,
            max: 2,
        }),
        &[Instruction::DamageDivided { total: 2 }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(16539)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
