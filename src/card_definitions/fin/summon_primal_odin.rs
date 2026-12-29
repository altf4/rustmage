// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::DESTROY],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::GrantSourcePermanentTrigger(3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::draw(2),
                Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
        ),
    ],
    ..CardRules::EMPTY
};
