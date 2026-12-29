// Direct typed behavior; complete Oracle and pinned executable sources reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEATHTOUCH,
            },
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::DEATHTOUCH),
        ],
    )],
    ..CardRules::EMPTY
};
