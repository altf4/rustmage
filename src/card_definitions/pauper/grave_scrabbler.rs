pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Black],
            ))],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersMadnessPaid,
            targets: one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
