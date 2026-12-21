pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            min: 0,
            max: 2,
            rule: TargetRule::Creature,
        }),
        &[Instruction::Tap],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(10358)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
