pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::OtherCreatures,
                factor: 1,
            },
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::ControlledCreatureDeath,
                ability: 0,
                once: false,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::exile_and_play_through_next_turn(1)],
    }],
    ..CardRules::EMPTY
};
