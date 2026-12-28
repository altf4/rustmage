pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyCreaturesWithPowerAtLeast(3)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17564)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
