// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/cheerful_osteomancer_raise_dead"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
