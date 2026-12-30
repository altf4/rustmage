pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Knight"),
        }),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
        }],
    }],
    ..CardRules::EMPTY
};
