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
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::RequireTargetsAttackPlayerUntilNextTurn],
        ),
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::discard(1), Instruction::draw(1)],
        ),
        ActivatedAbility::loyalty(
            0,
            one(TargetRule::Filtered {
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
            &[Instruction::ExileGraveyardTargetCopyWithNextEndStepExile {
                keywords: Keywords::HASTE,
                ability: 0,
            }],
        ),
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
