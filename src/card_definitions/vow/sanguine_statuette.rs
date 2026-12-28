pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::AnimateSource(AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Additional(&["Vampire"]),
                    base: Some((3, 3)),
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::EndOfTurn,
                }),
            ],
        },
    ],
    ..CardRules::EMPTY
};
