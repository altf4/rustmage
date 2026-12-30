pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::ControlledSubtypeAttacksAny(&["Frog"]),
            &[Instruction::mill(PlayerSet::Controller, 3)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary,
            &[Instruction::ExileGraveyardArrival {
                from: TriggerObject::Event,
                result: ArrivalExile::WithCounter(CounterKind::Croak),
            }],
        ),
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
