pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::RETURN_TO_HAND]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Blue],
        ))],
    )],
    ..CardRules::EMPTY
};
