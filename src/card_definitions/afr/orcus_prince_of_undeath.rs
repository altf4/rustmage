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
                    Instruction::GrowCreaturesScaled {
                        filter: CreatureFilter {
                            relation: -1,
                            other: true,
                            subtype: None,
                            keyword: Keywords::NONE,
                            attacking: false,
                            tokens: None,
                            artifact: false,
                        },
                        excluding_subtype: None,
                        amount: AmountValue::ChosenX,
                        power: -1,
                        toughness: -1,
                    },
                    Instruction::LoseLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
                ],
            },
            SpellMode {
                text: "Return up to X target creature cards with total mana value X or less from your graveyard to the battlefield. They gain haste until end of turn.",
                targets: TargetPlan::Single(TargetSpec {
                    rule: TargetRule::Grouped {
                        base: &TargetRule::Object {
                            zone: TargetZone::Graveyard,
                            kinds: 1,
                            relation: 0,
                            other: false,
                            nonland: false,
                            tapped: false,
                            min_mana: 0,
                            max_mana: u32::MAX,
                        },
                        constraint: TargetGroupConstraint::TotalManaValueAtMostX,
                    },
                    min: 0,
                    max: usize::MAX,
                }),
                program: &[
                    Instruction::UpToTargets(AmountValue::ChosenX),
                    Instruction::ReturnGraveyardTargetsWithKeywordsUntilEndTurn(Keywords::HASTE),
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
