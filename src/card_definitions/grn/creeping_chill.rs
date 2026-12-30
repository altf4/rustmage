pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::damage_players(PlayerSet::Opponent, 3),
            Instruction::gain_life(3),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::SelfEntersGraveyardFromLibrary,
        },
        &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Graveyard), 3),
            Instruction::ExileSourceFromZoneOrSkip {
                zone: TargetZone::Graveyard,
                skip: 2,
            },
            Instruction::damage_players(PlayerSet::Opponent, 3),
            Instruction::gain_life(3),
        ],
    )],
    ..CardRules::EMPTY
};
