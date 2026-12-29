pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::IfActivationOrdinalAtLeast {
                minimum: 4,
                skip: 1,
            },
            Instruction::schedule_next(TriggerStep::End, 0),
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
