pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES,
                minimum: Some(4),
                maximum: None,
            },
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeOrDiscard { nonland: false },
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::Skip(1),
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::SourcePower),
        ],
    }],
    ..CardRules::EMPTY
};
