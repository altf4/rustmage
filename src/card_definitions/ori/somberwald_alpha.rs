pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledCreatureBecomesBlocked,
        &[Instruction::grow(Subject::Entering, 1, 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        one(TargetRule::your_permanent(CREATURE_KIND)),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::TRAMPLE,
        }],
    )],
    ..CardRules::EMPTY
};
