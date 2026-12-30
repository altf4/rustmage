// Direct typed behavior; complete Oracle body and pinned XMage sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            }),
            predicate: &TargetPredicate::Subtype("Merfolk"),
        }),
        program: &[Instruction::grow(Subject::Targets, 2, 0)],
    }],
    ..CardRules::EMPTY
};
