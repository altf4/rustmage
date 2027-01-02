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
        split_parent: Some(Card::from_catalogue_id(20032)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
