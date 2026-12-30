pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        battle_defense: 4,
        ..CardExtras::TRANSFORMING
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::search(
        SearchSpec::reveal_to_hand(
            SearchFilter::AnyOf(&[
                SearchFilter::Subtype("Aura"),
                SearchFilter::Subtype("God"),
                SearchFilter::Subtype("Demigod"),
            ]),
            1,
        ),
    )])],
    ..CardRules::EMPTY
};
