pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter {
                    subtype: Some("Ral"),
                    ..CountFilter::controlled(PLANESWALKER_KIND)
                }),
                1,
            ),
            event: &TriggerCondition::SelfAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::ControllerHandSize),
            power: 1,
            toughness: 0,
        }],
    }],

    ..CardRules::EMPTY
};
