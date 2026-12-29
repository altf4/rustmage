// Only actual nontoken controlled deaths make tapped Zombies; the sacrifice is once per turn.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::StartYourEngines],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::When {
            guard: StepGuard::at_least(StatValue::ControllerSpeed, 4),
            event: &TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
        },
        &[Instruction::create_tapped_tokens(Card(5258), 1)],
    )],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::ZERO
            },
            &[Instruction::surveil(1)],
        )
    }],
    ..CardRules::EMPTY
};
