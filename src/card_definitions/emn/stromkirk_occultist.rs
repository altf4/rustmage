pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Red],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
