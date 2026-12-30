pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    }],
    activated: &[ActivatedAbility::cycling_with(
        generic(1),
        &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Mountain"),
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
