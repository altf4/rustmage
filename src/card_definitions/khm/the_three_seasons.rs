pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::mill(PlayerSet::Controller, 3)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::up_to(2, TargetRule::SNOW_PERMANENT_IN_YOUR_GRAVEYARD),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ShuffleFromEachGraveyard,
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(3),
                optional_skip: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
