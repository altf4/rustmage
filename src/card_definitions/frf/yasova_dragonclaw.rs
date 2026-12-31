pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        }),
        program: &[
            Instruction::MayPayManaAlternatives {
                costs: &[
                    ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]),
                    ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Red]),
                    ManaCost::with_symbols(1, &[ChoiceColor::Red; 2]),
                ],
                skip: 3,
            },
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
