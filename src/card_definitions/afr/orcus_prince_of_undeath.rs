pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Each other creature gets -X/-X until end of turn. You lose X life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::affect_group(
                        BattlefieldGroup::Creatures(&[CreatureFilter {
                            other: true,
                            ..CreatureFilter::ANY
                        }]),
                        BattlefieldGroupEffect::Modify {
                            power: -1,
                            toughness: -1,
                            amount: AmountValue::ChosenX,
                            keywords: Keywords::NONE,
                        },
                    ),
                    Instruction::LoseLife(PlayerSet::Controller, AmountValue::ChosenX),
                ],
            },
            SpellMode {
                text: "Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn.",
                targets: TargetPlan::up_to(
                    usize::MAX,
                    TargetRule::Grouped {
                        base: &TargetRule::in_your_graveyard(1),
                        constraint: TargetGroupConstraint::TotalManaValueAtMostX,
                    },
                ),
                program: &[
                    Instruction::UpToTargets(AmountValue::ChosenX),
                    Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(Keywords::HASTE),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
