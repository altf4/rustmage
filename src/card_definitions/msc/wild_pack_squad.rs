// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(1, TargetRule::CREATURE),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
        }],
    }],
    ..CardRules::EMPTY
};
