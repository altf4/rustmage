pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5346),
                amount: 1,
                tapped: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    artifact_enchantment_or_token: false,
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
