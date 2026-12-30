// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::WITHER),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::TargetCount {
                filter: &CastFilter::InstantSorcery,
                count: 1,
            },
            ordinal: None,
        },
        &[Instruction::MayCopyCastSpellWithKeywords(Keywords::WITHER)],
    )],
    ..CardRules::EMPTY
};
