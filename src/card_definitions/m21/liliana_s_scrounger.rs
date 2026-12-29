pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::CreatureDied,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::Loyalty,
                filter: BattlefieldFilter {
                    kinds: 64,
                    subtype: Some("Liliana"),
                    ..BattlefieldFilter::YOURS
                },
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }],
    }],
    ..CardRules::EMPTY
};
