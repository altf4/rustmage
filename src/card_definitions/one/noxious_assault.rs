pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 2,
            },
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureBlocks,
                ability: 0,
                once: false,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddPoison(PlayerSet::EventObjectController, 1)],
    }],
    ..CardRules::EMPTY
};
