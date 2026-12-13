pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec {
                subtract_hand_size: true,
                ..DiceRollSpec::D20
            }),
            Instruction::IfDieResult {
                minimum: i64::MIN,
                maximum: 0,
                skip: 1,
            },
            Instruction::DiscardHandRememberCount(PlayerSet::Controller),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::ReturnRandomGraveyardCardToHand,
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger { ability: 0 },
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseGame(PlayerSet::EventPlayer)],
    }],
    ..CardRules::EMPTY
};
