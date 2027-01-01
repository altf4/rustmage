pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::Red),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBlocks,
            &[Instruction::damage_players(PlayerSet::Controller, 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::prevent_blocking(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
