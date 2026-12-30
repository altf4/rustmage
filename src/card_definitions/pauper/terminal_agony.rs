pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::DESTROY]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Red],
        ))],
    )],
    ..CardRules::EMPTY
};
