// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                nonland: true,
                ..ObjectTarget::ANY
            }),
            predicate: &TargetPredicate::Nontoken,
        }),
        program: &[Instruction::BlinkUntilEndStep { under_owner: true }],
    }],
    ..CardRules::EMPTY
};
