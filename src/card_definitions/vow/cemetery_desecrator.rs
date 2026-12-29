pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileCardFromAnyGraveyardRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        other: true,
                        ..SacrificeFilter::ANY
                    },
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::modal(&[
                SpellMode {
                    text: "Remove X counters from target permanent.",
                    targets: one(TargetRule::PERMANENT),
                    program: &[Instruction::RemoveTargetCountersEqualToReflexiveValue],
                },
                SpellMode {
                    text: "Target creature an opponent controls gets -X/-X.",
                    targets: one(TargetRule::OPPOSING_CREATURE),
                    program: &[Instruction::Grow {
                        subject: Subject::Targets,
                        amount: AmountValue::ReflexiveTargetLimit,
                        power: -1,
                        toughness: -1,
                    }],
                },
            ])],
        },
    ],
    ..CardRules::EMPTY
};
