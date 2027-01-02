pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::OpposingCreatureSubtype("Illusion"),
            StaticAbilityFragment::OpposingCreatureTargetTrigger { ability: 0 },
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfTargeted {
            relation: CastRelation::Any,
            spells_only: false,
        }),
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
