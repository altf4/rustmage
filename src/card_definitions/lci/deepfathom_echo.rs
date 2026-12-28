pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Explore(Subject::Source),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: true,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::OTHER_CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::CopySourceFromRememberedPermanent,
        ],
    }],
    ..CardRules::EMPTY
};
