pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::grow_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            -1,
            -1,
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(3855)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
