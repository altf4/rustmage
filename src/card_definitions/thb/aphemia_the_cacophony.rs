pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 32,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::create_tokens(Card::from_catalogue_id(5258), 1),
        ],
    }],
    ..CardRules::EMPTY
};
