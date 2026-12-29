const BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::Sum(&[
        StatValue::AtLeast {
            value: &StatValue::GRAVEYARD_CARDS,
            minimum: 7,
        },
        StatValue::AtLeast {
            value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
            minimum: 7,
        },
    ]),
    2,
    0,
);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(BONUS)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::mill(PlayerSet::Targeted, 3)],
    }],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
