// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                nonland: true,
                ..BattlefieldFilter::YOURS
            }]),
            BattlefieldGroupEffect::UNTAP,
        )],
    }],
    ..CardRules::EMPTY
};
