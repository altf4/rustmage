const STATIONED: StatValue = StatValue::AtLeast {
    value: &StatValue::SourceCounters(CounterKind::Charge),
    minimum: 12,
};
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(7),
    toughness: Some(15),
    own_turn: false,
    condition: Some(STATIONED),
};
const MULTICOLORED: AmountValue = AmountValue::Stat(StatValue::MulticoloredPermanentsYouControl);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Charge,
                minimum: 12,
                form: SourceCreatureForm::AddCreature,
                subtypes: &[],
                keywords: Keywords::FLYING,
            },
            StaticAbilityFragment::BaseStatSetter(BASE),
        ],
    }],
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5309),
            amount: MULTICOLORED,
            tapped: true,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::at_least(StatValue::SourceCounters(CounterKind::Charge), 12),
                event: &TriggerCondition::SelfAttacks,
            },
            &[Instruction::Draw(PlayerSet::Controller, MULTICOLORED)],
        ),
    ],
    activated: &[ActivatedAbility {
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
    }],
    ..CardRules::EMPTY
};
