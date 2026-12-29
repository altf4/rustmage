// Direct typed behavior from Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::ward_life::<3>(),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[
                Instruction::Explore(Subject::Source),
                Instruction::DestroyOthersIfSourcePowerTwenty,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
