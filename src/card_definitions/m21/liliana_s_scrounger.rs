pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::EACH_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::Loyalty,
                filter: BattlefieldFilter {
                    kinds: PLANESWALKER_KIND,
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
