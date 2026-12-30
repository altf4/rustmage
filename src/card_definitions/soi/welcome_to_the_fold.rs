pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::ToughnessAtMost(AmountValue::MadnessXOr(2)),
                skip: 1,
            },
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCastWithX(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Blue; 2],
        ))],
    )],
    ..CardRules::EMPTY
};
