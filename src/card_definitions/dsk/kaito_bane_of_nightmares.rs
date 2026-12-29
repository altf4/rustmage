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
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(1), &[Instruction::CreateEmblem(Card(5476))])
        },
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
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(0),
                &[
                    Instruction::surveil(2),
                    Instruction::If {
                        guard: StepGuard::OpponentLostLife,
                        skip: 1,
                    },
                    Instruction::draw(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                loyalty(-2),
                one(TargetRule::CREATURE),
                &[
                    Instruction::Tap(Subject::Targets),
                    Instruction::put_counters(Subject::Targets, CounterKind::Stun, 2),
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
