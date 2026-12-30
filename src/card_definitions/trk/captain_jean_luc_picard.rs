// Oracle and pinned XMage reviewed. Seven untapped Officers pay the search cost.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::Creature, CastFilter::Subtype("Spacecraft")]),
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(6008), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(7),
                filter: SacrificeFilter {
                    subtype: Some("Officer"),
                    ..SacrificeFilter::CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::SearchWithEntryCounters {
            player: PlayerSet::Controller,
            spec: SearchSpec {
                filter: SearchFilter::Subtype("Spacecraft"),
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: true,
            },
            amounts: &[(CounterKind::Charge, 7)],
        }],
    )],
    ..CardRules::EMPTY
};
