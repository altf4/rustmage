// Direct typed rules from the pinned Oracle and XMage sources.
const MERFOLK: TargetRule = TargetRule::Filtered {
    base: &TargetRule::your_permanent(0),
    predicate: &TargetPredicate::Subtype("Merfolk"),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(MERFOLK),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    ..CardRules::EMPTY
};
