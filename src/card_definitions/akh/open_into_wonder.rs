pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::TargetsExactlyX,
            Instruction::cannot_be_blocked(Subject::Targets),
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::draw(1)],
    )],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
