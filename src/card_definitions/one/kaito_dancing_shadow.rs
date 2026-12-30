pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
        &[
            Instruction::MayReturnCombatDamageContributor,
            Instruction::AllowSourceLoyaltyTwiceIfReturned,
        ],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
        ),
        ActivatedAbility::loyalty(0, TargetPlan::NONE, &[Instruction::draw(1)]),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(6684), 1)],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
