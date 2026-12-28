pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(9, 9),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPayCosts {
            subject: CounterSubject::Related,
            costs: &[ResolutionCost {
                objects: Some(ResolutionObjectCost {
                    cost: AdditionalCost::sacrifice(SacrificeFilter {
                        nonland: true,
                        ..SacrificeFilter::ANY
                    }),
                    count: 3,
                }),
                ..ResolutionCost::FREE
            }],
            exile: false,
        }],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileOnOwnTurnForLife],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
