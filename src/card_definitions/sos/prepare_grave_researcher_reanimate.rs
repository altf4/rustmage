// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
        &[
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            Instruction::LoseLifeTargetCardManaValue(PlayerSet::Controller),
        ],
    ),
    extras: &CardExtras {
        prepared_identity: Some("@prepare/grave_researcher_reanimate"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
