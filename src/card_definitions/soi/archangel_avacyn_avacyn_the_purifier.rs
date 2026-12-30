pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH
        .union(Keywords::FLYING)
        .union(Keywords::VIGILANCE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::INDESTRUCTIBLE,
        )]),
        TriggeredAbility::on_departure(
            DepartureRule {
                excluded_subtype: Some("Angel"),
                ..DepartureRule::YOUR_CREATURE_DIES
            },
            &[Instruction::ScheduleStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                ability: 2,
                this_turn_only: false,
            }],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Reflexive, &[Instruction::TransformSource]),
    ],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
