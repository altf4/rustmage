pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group_with_exile(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(2),
            Some(DamageExile::Creatures),
        )],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
