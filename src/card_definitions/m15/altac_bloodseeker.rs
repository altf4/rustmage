pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule::OPPOSING_CREATURE_DIES,
        &[
            Instruction::grow(Subject::Source, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FIRST_STRIKE.union(Keywords::HASTE),
            },
        ],
    )],
    ..CardRules::EMPTY
};
