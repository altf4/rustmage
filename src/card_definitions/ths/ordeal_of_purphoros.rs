pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacks,
            &[
                Instruction::put_counters(Subject::Attached, CounterKind::PlusOne, 1),
                Instruction::SacrificeSourceIfAttachedCounters { minimum: 3 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter::SOURCE,
                own_turn: false,
            },
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(3)],
        },
    ],
    ..CardRules::EMPTY
};
