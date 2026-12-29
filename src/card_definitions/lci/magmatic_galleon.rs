pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage(5)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::ExcessNoncombatDamageToCreatures {
                relation: CastRelation::Opponent,
            },
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
    ],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 5,
            toughness: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
