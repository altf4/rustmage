pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::Sacrifice,
                    players: PlayerSet::Controller,
                    amount: 1,
                    optional_skip: Some(1),
                    filter: SacrificeFilter {
                        subtype: Some("Blood"),
                        tokens: Some(true),
                        ..SacrificeFilter::ANY
                    },
                },
                Instruction::Grow {
                    subject: Subject::Source,
                    power: 2,
                    toughness: 2,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
