pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrDies,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::MoveOwnedGraveyardCard {
                        kinds: CREATURE_KIND,
                        to_bottom: false,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::OTHER_CREATURE,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::ReflexiveForChosenGraveyardExile { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::PutCountersOnOtherCreaturesSharingExiledType {
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
