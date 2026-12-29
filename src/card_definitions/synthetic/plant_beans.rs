pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalLandPlays(AmountValue::Fixed(1))],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(356)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
