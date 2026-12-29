// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ARTIFACTS: StatValue = StatValue::Count(CountFilter::controlled(ARTIFACT_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(ARTIFACTS, 5),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
