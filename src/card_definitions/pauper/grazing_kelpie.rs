pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ReturnDeath(ReturnDeathFilter::SourceWithoutCounter(
            CounterKind::MinusOne,
        )),
        &[Instruction::ReturnDeathCard(ReturnKind::Persist)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Blue])],
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::Bottom)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(3, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
