const TEFERI: StepGuard = StepGuard::at_least(
    StatValue::Count(CountFilter {
        subtype: Some("Teferi"),
        ..CountFilter::controlled(PLANESWALKER_KIND)
    }),
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: TEFERI,
            event: &TriggerCondition::SelfAttacks,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
