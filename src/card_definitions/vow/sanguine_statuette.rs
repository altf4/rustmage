pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(5346), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    subtype: Some("Blood"),
                    tokens: Some(true),
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            &[
                Instruction::may(1),
                Instruction::animate(
                    Subject::Source,
                    &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Additional(&["Vampire"]),
                        base: Some((3, 3)),
                        keywords: Keywords::HASTE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
