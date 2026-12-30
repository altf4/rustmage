const ARTIFACT_COUNT: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(ARTIFACT_COUNT, 3),
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::gain_life(1)],
    )],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            guard: ActivationGuard::at_least(ARTIFACT_COUNT, 3),
            ..ActivatedAbility::untargeted(
                ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
                &[Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::Artifact,
                    1,
                ))],
            )
        },
    ],
    ..CardRules::EMPTY
};
