pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::OnlyTargeted {
                filter: &CastFilter::Any,
                target: CastTarget::Permanent {
                    kinds: CREATURE_KIND,
                    relation: CastRelation::Any,
                    other: true,
                },
            },
            ordinal: None,
        },
        &[Instruction::MayCopyCastSpellTargetingSource],
    )],
    ..CardRules::EMPTY
};
