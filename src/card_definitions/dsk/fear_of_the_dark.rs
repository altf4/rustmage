pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksUnlessDefenderControlsCreatureSubtype("Glimmer"),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE.union(Keywords::DEATHTOUCH),
        }],
    )],
    ..CardRules::EMPTY
};
