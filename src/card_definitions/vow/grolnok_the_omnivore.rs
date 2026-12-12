pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ControlledSubtypeAttacksAny(&["Frog"]),
            targets: TargetPlan::NONE,
            program: &[Instruction::Mill(
                PlayerSet::Controller,
                MillAmount::Fixed(3),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileGraveyardArrivalWithCounter(
                CounterKind::Croak,
            )],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayOwnedExileWithCounter(
            CounterKind::Croak,
        )],
    }],
    ..CardRules::EMPTY
};
