pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 16 | 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::MayPayCosts {
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost {
                            kind: EffectChoiceKind::ExileGraveyardCards(1),
                            filter: SacrificeFilter {
                                kinds: 1,
                                source_only: false,
                                other: false,
                                nonland: false,
                                tokens: None,
                                keywords: Keywords::NONE,
                                subtype: None,
                                artifact_enchantment_or_token: false,
                            },
                        },
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::ReturnToHand,
        ],
    }],
    ..CardRules::EMPTY
};
