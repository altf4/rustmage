pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES,
            AmountValue::Fixed(3),
        )],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
