// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantSourcePermanentTrigger(3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(2),
                Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
        },
    ],
    ..CardRules::EMPTY
};
