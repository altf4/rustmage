pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::CounterDistribution {
                    kind: CounterKind::PlusOne,
                    filter: BattlefieldFilter::YOUR_CREATURE,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::SnowManaSpent,
                optional_skip: Some(0),
            },
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                }),
            ),
        ],
    ),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
