const SNAIL: SacrificeFilter = SacrificeFilter {
    subtype: Some("Snail"),
    ..SacrificeFilter::ANY
};
const SNAIL_PRESENT: StepGuard = StepGuard::at_least(
    StatValue::Count(CountFilter {
        subtype: Some("Snail"),
        ..CountFilter::controlled(0)
    }),
    1,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::SourceOr(&EntryPredicate::subtypes(&[
            "Rat",
        ]))),
        &[
            Instruction::If {
                guard: SNAIL_PRESENT,
                skip: 3,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SNAIL,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
            },
            Instruction::Skip(1),
            Instruction::create_tokens(Card(5621), 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SNAIL)),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Red],
            ))
        },
        &[
            Instruction::DamagePlayers(PlayerSet::Opponent, AmountValue::SacrificeCostPower),
            Instruction::Draw(PlayerSet::Controller, AmountValue::SacrificeCostPower),
        ],
    )],
    ..CardRules::EMPTY
};
