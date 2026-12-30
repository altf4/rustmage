pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCrewsVehicle,
        &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};
