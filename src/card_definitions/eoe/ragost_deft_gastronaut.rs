pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledArtifactFood(0)],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::gain_life(3)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::damage_players(PlayerSet::Opponent, 3)],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::GainedLife,
            event: &TriggerCondition::EACH_END_STEP,
        },
        &[Instruction::Untap(Subject::Source)],
    )],
    ..CardRules::EMPTY
};
