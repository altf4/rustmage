pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND))),
    aura: Some(AuraSpec {
        kinds: 65,
        relation: 1,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberAttachedController { skip: 2 },
            Instruction::sacrifice(
                PlayerSet::EventPlayer,
                SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
