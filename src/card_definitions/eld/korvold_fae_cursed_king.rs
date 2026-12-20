const PERMANENT: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    nonland: false,
    source_only: false,
    other: false,
    subtype: None,
    tokens: None,
    artifact_enchantment_or_token: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Controller,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    other: true,
                    ..PERMANENT
                },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: PERMANENT,
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::PutCounters {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
