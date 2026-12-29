// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::OTHER_CREATURE_DIES
            }),
            &[
                Instruction::may(1),
                Instruction::ExileGraveyardArrival {
                    from: TriggerObject::Event,
                    result: ArrivalExile::Link,
                },
            ],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::ZERO
        },
        &[Instruction::ChooseLinkedCreatureAbilities],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantChosenLinkedCreatureAbilities],
    }],
    ..CardRules::EMPTY
};
