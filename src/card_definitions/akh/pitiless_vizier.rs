// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    ..CardRules::EMPTY
};
