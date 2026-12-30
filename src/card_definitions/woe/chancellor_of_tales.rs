// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Adventure"),
            ordinal: None,
        },
        &[Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE)],
    )],
    ..CardRules::EMPTY
};
