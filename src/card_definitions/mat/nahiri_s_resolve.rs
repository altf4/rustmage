pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::HASTE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileControlledPermanentsRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        tokens: Some(false),
                        ..SacrificeFilter::ARTIFACT_OR_CREATURE
                    },
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::ScheduleStepWithExiledResult {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    ability: 1,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedExiledPermanentsToOwners],
        ),
    ],
    ..CardRules::EMPTY
};
