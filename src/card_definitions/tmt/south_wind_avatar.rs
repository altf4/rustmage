// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_OTHER_CREATURE_DIES),
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DeathEventToughness,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
