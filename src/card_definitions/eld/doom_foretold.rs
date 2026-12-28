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
            Instruction::Discard(PlayerSet::Active, AmountValue::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Active, AmountValue::Fixed(2)),
            Instruction::draw(1),
            Instruction::gain_life(2),
            Instruction::create_tokens(Card::from_catalogue_id(5259), 1),
            Instruction::SacrificeSource,
        ],
    }],
    ..CardRules::EMPTY
};
