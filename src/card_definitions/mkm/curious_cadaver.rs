pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    subtype: Some("Clue"),
                    ..SacrificeFilter::ANY
                },
            },
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    )],
    ..CardRules::EMPTY
};
