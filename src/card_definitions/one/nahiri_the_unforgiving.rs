const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
};
const GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Compleated,
        )],
    }],
    activated: &[
        ActivatedAbility {
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            program: &[Instruction::RequireTargetsAttackPlayerUntilNextTurn],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[
                Instruction::Discard(PlayerSet::Controller, 1),
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(0),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &GRAVEYARD,
                        predicate: &TargetPredicate::Kinds(1),
                    },
                    TargetRule::Filtered {
                        base: &GRAVEYARD,
                        predicate: &TargetPredicate::Subtype("Equipment"),
                    },
                ]),
                predicate: &TargetPredicate::ManaValueLessThanSourceCounter(CounterKind::Loyalty),
            }),
            program: &[Instruction::ExileGraveyardTargetCopyWithNextEndStepExile {
                keywords: Keywords::HASTE,
                ability: 0,
            }],
            ..LOYALTY
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    extras: &CardExtras {
        starting_loyalty: 5,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Red,
            secondary: ChoiceColor::White,
        }],
        replacement_effects: &[ReplacementSpec::Compleated],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
