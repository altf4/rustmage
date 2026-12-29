const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::loyalty(0), &[])
};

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
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::PreventTargetAttackAndBlockUntilNextTurn],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[Instruction::draw(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            program: &[Instruction::create_tokens(Card(6684), 1)],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
