const DISCARD_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
            life: 0,
            additional: AdditionalCost {
                kind: EffectChoiceKind::DiscardCards(printed_nonzero!(2)),
                filter: SacrificeFilter::ANY,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(1),
        )],
    }],
    static_groups: DISCARD_GROUPS,
    ..CardRules::EMPTY
};
