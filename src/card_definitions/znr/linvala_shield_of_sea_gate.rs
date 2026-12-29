pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::PartySize, 4),
            event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        },
        targets: one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        program: &[
            Instruction::PreventTargetAttackAndBlockUntilNextTurn,
            Instruction::PreventTargetActivationsUntilNextTurn,
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[
            Instruction::may(2),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::HEXPROOF),
            Instruction::Skip(1),
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::INDESTRUCTIBLE),
        ],
    )],
    ..CardRules::EMPTY
};
