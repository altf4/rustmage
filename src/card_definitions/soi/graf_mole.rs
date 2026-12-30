pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Sacrificed {
            own_turn: false,
            filter: SacrificeFilter {
                subtype: Some("Clue"),
                ..SacrificeFilter::ANY
            },
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
