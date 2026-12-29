const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::loyalty(1), &[])
};
const GRAVEYARD: TargetRule = TargetRule::in_your_graveyard(0);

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
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::RequireTargetsAttackPlayerUntilNextTurn],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[Instruction::discard(1), Instruction::draw(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(0),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Union(&[
                    TargetRule::Filtered {
                        base: &GRAVEYARD,
                        predicate: &TargetPredicate::Kinds(CREATURE_KIND),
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
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    extras: &CardExtras {
        starting_loyalty: 5,
        phyrexian_spell_symbols: &[PhyrexianSymbol::Hybrid {
            primary: ChoiceColor::Red,
            secondary: ChoiceColor::White,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
