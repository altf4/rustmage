pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OtherControlledCreature),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::GrantEntryChosenPermanentKeywords(
            Keywords::INDESTRUCTIBLE,
        )],
    )],
    ..CardRules::EMPTY
};
