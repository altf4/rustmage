pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::OPPOSING_CREATURE)),
    aura: Some(AuraSpec {
        kinds: CREATURE_KIND,
        relation: CastRelation::Opponent,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::TargetCount {
                filter: &CastFilter::Any,
                count: 1,
            },
            ordinal: None,
        },
        &[Instruction::ChangeSingleCastSpellTargetToAttached],
    )],
    ..CardRules::EMPTY
};
