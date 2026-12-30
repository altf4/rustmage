// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(0)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/emeritus_of_abundance_regrowth"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
