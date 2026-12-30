pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Red],
        ))],
    )],
    ..CardRules::EMPTY
};
