pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersOrDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                        kinds: 1,
                        to_bottom: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        kinds: 1,
                        source_only: false,
                        other: true,
                        nonland: false,
                        tokens: None,
                        keywords: Keywords::NONE,
                        subtype: None,
                        artifact_enchantment_or_token: false,
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCountersOnOtherCreaturesSharingExiledType {
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
