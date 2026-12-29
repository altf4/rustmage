pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        &[Instruction::AddRetainedManaScaled {
            color: 3,
            amount: AmountValue::Fixed(1),
            retention: ManaRetention::Turn,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BoastTwiceOnOwnTurn],
    }],
    ..CardRules::EMPTY
};
