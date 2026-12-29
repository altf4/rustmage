const STATION: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: AmountValue::TappedCostCreaturePower,
        }],
    )
};

const BASE_MANA: ActivatedAbility = ActivatedAbility::TAP_BLACK;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        BASE_MANA,
        STATION,
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                tap: true,
                life: 2,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
            },
            program: &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::SacrificeCostPower,
            )],
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Charge,
                minimum: 12,
            },
            sorcery: true,
            ..BASE_MANA
        },
    ],
    ..CardRules::EMPTY
};
