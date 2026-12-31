pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            other: true,
            ..ObjectTarget::ANY
        })),
        program: &[Instruction::GrantKeywordsWhileSourceControlled(
            Keywords::INDESTRUCTIBLE,
        )],
    }],
    ..CardRules::EMPTY
};
