pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnGraveyardCreaturesWithPowerAtMost(2)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17564)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
