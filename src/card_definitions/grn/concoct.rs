pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Surveil(3),
            Instruction::ChooseGraveyardReturnCount(AmountValue::Fixed(1)),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11508)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
