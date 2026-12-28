pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHandCounting,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 32,
                    ..SacrificeFilter::ANY
                },
                amount: 1,
                optional_skip: Some(2),
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
        ],
    }],
    ..CardRules::EMPTY
};
