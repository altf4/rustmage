pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::OPPOSING_CREATURES,
            AmountValue::Fixed(1),
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1792)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
