pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::FaceDownCreature),
            &[
                Instruction::may(1),
                Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature,
            &[Instruction::grow(Subject::Event, 2, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
