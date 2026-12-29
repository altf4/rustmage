// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_most(
                StatValue::NamedCount {
                    filter: CountFilter::controlled(CREATURE_KIND),
                    name: "Darkstar",
                },
                0,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5534), 1)],
    }],
    ..CardRules::EMPTY
};
