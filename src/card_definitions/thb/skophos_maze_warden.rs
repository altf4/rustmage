pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::grow(Subject::Source, 1, -1)],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OtherCreatureTargetedByControlledLandAbility {
            name: "Labyrinth of Skophos",
        },
        &[
            Instruction::may_if(OptionalCondition::SourceCanFightEventCreature, 1),
            Instruction::FightEventCreature,
        ],
    )],
    ..CardRules::EMPTY
};
