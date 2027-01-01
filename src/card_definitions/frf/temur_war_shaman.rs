pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEnters,
            &[Instruction::ManifestLibraryTop],
        ),
        TriggeredAbility {
            condition: TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[
                Instruction::may(1),
                Instruction::FightEventCreatureWithTarget(0),
            ],
        },
    ],
    ..CardRules::EMPTY
};
