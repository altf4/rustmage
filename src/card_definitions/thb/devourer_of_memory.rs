pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardsEnterYourGraveyardFromLibrary,
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue, ChoiceColor::Black],
        )),
        &[Instruction::mill(PlayerSet::Controller, 1)],
    )],
    ..CardRules::EMPTY
};
