// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Adventure"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE)],
    }],
    ..CardRules::EMPTY
};
