pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberCount(AmountValue::Fixed(0)),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeAndCount,
                players: PlayerSet::Active,
                filter: SacrificeFilter {
                    nonland: true,
                    tokens: Some(false),
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(6),
            Instruction::Discard(PlayerSet::Active, 1),
            Instruction::LoseLife(PlayerSet::Active, 2),
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::create_tokens(Card::from_catalogue_id(5259), 1),
            Instruction::SacrificeSource,
        ],
    }],
    ..CardRules::EMPTY
};
