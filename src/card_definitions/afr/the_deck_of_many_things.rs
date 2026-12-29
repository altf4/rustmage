pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[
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
            Instruction::draw(2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::ChooseGraveyardReturnFromEitherWithDeathTrigger { ability: 0 },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::LoseGame(PlayerSet::EventPlayer)],
    )],
    ..CardRules::EMPTY
};
