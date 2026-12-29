pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter {
                    kinds: 32,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                SacrificeValue::ManaValue,
                1,
            ),
            Instruction::SearchSacrificedManaValue {
                kinds: 1,
                increment: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
