pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
            Instruction::gain_life(3),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black],
        ))],
    )],
    ..CardRules::EMPTY
};
