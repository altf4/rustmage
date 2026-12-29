pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OtherControlledCreature),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::GrantEntryChosenPermanentKeywords(
            Keywords::INDESTRUCTIBLE,
        )],
    )],
    ..CardRules::EMPTY
};
