pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -3, -3)],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            3,
            &[ChoiceColor::Black],
        ))],
    )],
    ..CardRules::EMPTY
};
