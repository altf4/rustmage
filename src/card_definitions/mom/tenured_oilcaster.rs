// Directly authored from the pinned Oracle and XMage implementation.
const GRAVEYARD_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
        minimum: 8,
    },
    3,
    0,
);
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(GRAVEYARD_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::MENACE,
    static_groups: STATIC,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::mill(PlayerSet::Each, 1)],
    }],
    ..CardRules::EMPTY
};
