pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5296), 1),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2340)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
