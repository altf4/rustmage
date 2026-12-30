// Pinned Oracle/XMage provenance is recorded in the paired JSON.
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(3),
    toughness: Some(4),
    own_turn: true,
    condition: Some(StatValue::SourceCounters(CounterKind::Loyalty)),
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::SourceCounterCreature {
            own_turn: true,
            kind: CounterKind::Loyalty,
            minimum: 1,
            form: SourceCreatureForm::Creature,
            subtypes: &["Ninja"],
            keywords: Keywords::HEXPROOF,
        },
        StaticAbilityFragment::BaseStatSetter(BASE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card(5476))],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::ReturnUnblockedAttacker,
                        filter: SacrificeFilter::CREATURE,
                    }),
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        1,
                        &[ChoiceColor::Blue, ChoiceColor::Black],
                    ))
                },
                &[Instruction::PutHandSourceAttacking],
            )
        },
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::surveil(2),
                Instruction::If {
                    guard: StepGuard::OpponentLostLife,
                    skip: 1,
                },
                Instruction::draw(1),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::CREATURE),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::put_counters(Subject::Targets, CounterKind::Stun, 2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
